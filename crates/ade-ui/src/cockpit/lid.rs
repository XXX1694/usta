use ade_core::LidHold;
use ade_words as say;
use gpui_kit::Context;

use super::{Cockpit, Trouble};

const KEY: &str = "lid-of-the-mac";

impl Cockpit {
    pub(super) fn follows_the_lid(&mut self, cx: &mut Context<Self>) {
        let lid = self.state.queue().rules().lid;
        if std::mem::replace(&mut self.at_the_host.lid, lid) == lid {
            return;
        }
        let told = match lid {
            LidHold::NotGivenBack => say::home::lid_not_given_back(),
            LidHold::Refused => say::home::lid_refused(),
            _ => return,
        };
        self.report(Trouble::new(KEY, say::settings::lid_closed(), told), cx);
    }
}
