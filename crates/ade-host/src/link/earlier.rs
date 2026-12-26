use ade_core::StoreTrouble;

use super::ends::{end_those, held};
use super::holder::Holder;
use crate::serve::BUILD;
use crate::stop::stop;
use crate::wire::{Seen, Welcome};

fn may_go(welcome: &Welcome, is_earlier: bool) -> bool {
    let has_ended = |seen: &Seen| seen.ended.is_some();
    let is_empty = match is_earlier {
        true => welcome.terminals.iter().all(has_ended),
        false => welcome.terminals.is_empty(),
    };
    is_empty && !welcome.leaves_somebody && (is_earlier || welcome.build != BUILD)
}

impl Holder {
    pub(super) fn may_be_renewed(&self, welcome: &Welcome) -> bool {
        !self.was_renewed && may_go(welcome, self.is_earlier)
    }

    pub(super) async fn renews(&mut self, welcome: &Welcome) {
        self.was_renewed = true;
        let build = &welcome.build;
        match stop(&self.place).await {
            Ok(_) => tracing::info!(%build, "a host of another version nobody needed was ended"),
            Err(error) => tracing::warn!(%error, "a host of another version stays"),
        }
    }

    pub(super) fn looks_again(&self, welcome: &Welcome) -> bool {
        let has_nobody_here = held(&self.ends).is_empty();
        let is_another = self.is_earlier || welcome.build != BUILD;
        is_another && !self.was_renewed && self.looks_left > 0 && has_nobody_here
    }

    pub(super) fn speaks_otherwise(&mut self, welcome: &Welcome) -> String {
        self.is_earlier = true;
        let said = format!(
            "the host of version {} speaks another protocol",
            welcome.build
        );
        self.speech.is_shut(StoreTrouble::HostIsEarlier, &said);
        end_those(&self.ends, &said, |kept| kept.begins.is_some());
        said
    }
}

#[cfg(test)]
mod tests {
    use ade_core::TerminalId;
    use ade_terminal::GridSize;
    use serde_json::Value;

    use super::*;
    use crate::wire::{End, LedgerIs, PROTOCOL};

    fn welcome(build: &str, ended: &[bool]) -> Welcome {
        let seen = |ended: &bool| Seen {
            terminal: TerminalId::new(),
            session: None,
            title: None,
            size: GridSize::new(80, 24).into(),
            ended: ended.then_some(End {
                code: Some(0),
                signal: None,
                by_usta: false,
            }),
            about: Value::Null,
        };
        Welcome {
            protocol: PROTOCOL,
            build: build.to_owned(),
            pid: 1,
            terminals: ended.iter().map(seen).collect(),
            heard: 0,
            refused: Vec::new(),
            ledger: LedgerIs::Open,
            leaves_somebody: false,
            guests: 0,
        }
    }

    #[test]
    fn a_host_of_another_version_is_ended_only_when_nobody_needs_it() {
        for (build, ended, is_earlier, may) in [
            ("0.0.1", &[][..], false, true),
            ("0.0.1", &[true][..], false, false),
            ("0.0.1", &[true, true][..], true, true),
            ("0.0.1", &[true, false][..], true, false),
            (BUILD, &[][..], false, false),
            (BUILD, &[][..], true, true),
        ] {
            let mut welcome = welcome(build, ended);
            assert_eq!(may_go(&welcome, is_earlier), may, "{build} {ended:?}");
            welcome.leaves_somebody = true;
            assert!(!may_go(&welcome, is_earlier), "a server still runs there");
        }
    }
}
