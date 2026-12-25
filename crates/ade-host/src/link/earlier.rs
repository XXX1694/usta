use ade_core::StoreTrouble;

use super::holder::Holder;
use crate::serve::BUILD;
use crate::stop::stop;
use crate::wire::Welcome;

fn is_another_build_nobody_needs(welcome: &Welcome) -> bool {
    let is_empty = welcome.terminals.iter().all(|seen| seen.ended.is_some());
    is_empty && welcome.build != BUILD
}

impl Holder {
    pub(super) fn may_be_renewed(&self, welcome: &Welcome) -> bool {
        !self.was_renewed && !self.is_back && is_another_build_nobody_needs(welcome)
    }

    pub(super) async fn renews(&mut self, welcome: &Welcome) {
        self.was_renewed = true;
        let build = &welcome.build;
        match stop(&self.place).await {
            Ok(_) => tracing::info!(%build, "a host of another version nobody needed was ended"),
            Err(error) => tracing::warn!(%error, "a host of another version stays"),
        }
    }

    pub(super) fn speaks_otherwise(&self, welcome: &Welcome) -> String {
        let said = format!(
            "the host of version {} speaks another protocol",
            welcome.build
        );
        self.speech.is_shut(StoreTrouble::HostIsEarlier, &said);
        said
    }
}

#[cfg(test)]
mod tests {
    use ade_core::TerminalId;
    use ade_terminal::GridSize;
    use serde_json::Value;

    use super::*;
    use crate::wire::{End, LedgerIs, PROTOCOL, Seen};

    fn welcome(build: &str, ended: &[bool]) -> Welcome {
        let seen = |ended: &bool| Seen {
            terminal: TerminalId::new(),
            session: None,
            title: None,
            size: GridSize::new(80, 24).into(),
            ended: ended.then_some(End {
                code: Some(0),
                signal: None,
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
        }
    }

    #[test]
    fn a_host_of_another_version_is_ended_only_when_nobody_works_there() {
        for (build, ended, is_ended) in [
            ("0.0.1", &[][..], true),
            ("0.0.1", &[true, true][..], true),
            ("0.0.1", &[true, false][..], false),
            (BUILD, &[][..], false),
        ] {
            let welcome = welcome(build, ended);
            assert_eq!(is_another_build_nobody_needs(&welcome), is_ended);
        }
    }
}
