use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_bridge::readiness::names_a_gateway;
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;

#[derive(Default)]
pub(super) struct Gateways(HashMap<PathBuf, bool>);

impl Gateways {
    pub(super) fn has(&self, root: &Path) -> bool {
        self.0.get(root).copied().unwrap_or_default()
    }
}

impl Cockpit {
    pub(super) fn look_for_gateways(&mut self, cx: &mut Context<Self>) {
        if !self.readiness().account.needs_sign_in() {
            self.repairs.gateways.0.clear();
            return;
        }
        let unread: Vec<PathBuf> = self
            .state
            .active_sessions()
            .map(|session| session.project_root.clone())
            .filter(|root| !self.repairs.gateways.0.contains_key(root))
            .collect();
        for root in unread {
            self.repairs.gateways.0.insert(root.clone(), false);
            let asked = root.clone();
            let look = cx.background_spawn(async move { names_a_gateway(&asked) });
            cx.spawn(async move |this, cx| {
                if look.await {
                    this.update(cx, |this, cx| {
                        this.repairs.gateways.0.insert(root, true);
                        cx.notify();
                    })
                    .ok();
                }
            })
            .detach();
        }
    }
}
