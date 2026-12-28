use std::sync::Arc;

use ade_core::{BusEvent, BusRecv, StoreAsk, TaskSession, Worn, time};
use gpui_kit::Context;

use super::Cockpit;
use crate::session_sign;

impl Cockpit {
    pub(super) fn hands_out_signs(&self, batch: &mut [BusRecv]) -> Vec<Arc<TaskSession>> {
        let mut living: Vec<Arc<TaskSession>> = self.state.sessions().to_vec();
        let mut signed = Vec::new();
        let now = time::now();
        for message in batch {
            let BusRecv::Event(BusEvent::Session(heard)) = message else {
                continue;
            };
            match living.iter().position(|known| known.id == heard.id) {
                Some(at) => {
                    let worn = living[at].sign;
                    if heard.sign.is_none() && worn.is_some() {
                        Arc::make_mut(heard).sign = worn;
                    }
                    living[at] = Arc::clone(heard);
                }
                None => {
                    if Worn::begins_now(heard, now) {
                        let worn = Worn::handed_out(living.iter().map(|known| &**known));
                        Arc::make_mut(heard).sign = Some(worn);
                        signed.push(Arc::clone(heard));
                    }
                    living.push(Arc::clone(heard));
                }
            }
        }
        signed
    }

    pub(super) fn keeps_the_signs(
        &mut self,
        signed: Vec<Arc<TaskSession>>,
        cx: &mut Context<Self>,
    ) {
        for session in signed {
            let session = Box::new(TaskSession::clone(&session));
            self.keep(StoreAsk::Marks { session }, cx);
        }
    }

    pub(super) fn wears(&self, id: ade_core::SessionId, cx: &mut Context<Self>) {
        if let Some(session) = self.state.session(id) {
            session_sign::learn(session, cx);
        }
    }
}
