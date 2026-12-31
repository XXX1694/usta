use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::Duration;

use ade_core::SessionId;
use ade_devices::phones::Phone;
use ade_mcp::Workshop;
use gpui_kit::{AnyWindowHandle, Context, Task, Window};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::cockpit::{Cockpit, RunState};
use crate::terminals::RUN_TAB;
use crate::tokens::waits;

const ANSWERS_WITHIN: Duration = waits::A_RUN_IS_ANSWERED;
const BEGINS_WITHIN: Duration = waits::A_RUN_BEGINS;
const SILENT: &str = "Usta did not answer in time. Try once more.";
const NO_WINDOW: &str = "The Usta window is closed, the project cannot be run.";
const ANOTHER_PHONE: &str = "The person runs this project on another device. Ask them to choose \
                             this phone in Preview.";
const NO_COMMAND: &str = "This project has no command that would run it on a phone. Ask the person \
                          to press Run.";
const NOT_APPROVED: &str = "The person has not approved the run command of this project yet. Ask \
                            them to press Run once.";
const RUNS_ALREADY: &str = "The project runs already in the Run tab. Read it with device_logs, or \
                            ask the person to stop it first.";
const CHANGED: &str = "The run command changed since the person was asked. Call device_run again.";

const PERHAPS: &str = "Usta began the run and did not say how it went. Look with device_logs before \
                       you call it again.";

type Answer<T> = SyncSender<Result<T, String>>;

const WAITS: u8 = 0;
const TAKEN: u8 = 1;
const GONE: u8 = 2;

#[derive(Clone, Default)]
struct Asker(Arc<AtomicU8>);

impl Asker {
    fn turns(&self, into: u8) -> bool {
        let now = Ordering::SeqCst;
        self.0.compare_exchange(WAITS, into, now, now).is_ok()
    }

    fn is_taken(&self) -> bool {
        self.turns(TAKEN)
    }

    fn goes(&self) -> bool {
        self.turns(GONE)
    }
}

enum Wants {
    Plan(String, Answer<String>),
    Run(String, String, Asker, Answer<()>),
    Print(Answer<Option<String>>),
}

struct Bell(UnboundedSender<(SessionId, Wants)>);

impl Bell {
    fn rings<T>(
        &self,
        session: SessionId,
        wants: impl FnOnce(Answer<T>) -> Wants,
    ) -> Result<T, String> {
        let (tell, told) = sync_channel(1);
        let is_heard = self.0.send((session, wants(tell)));
        is_heard.map_err(|_| NO_WINDOW.to_owned())?;
        told.recv_timeout(ANSWERS_WITHIN)
            .unwrap_or_else(|_| Err(SILENT.to_owned()))
    }
}

impl Workshop for Bell {
    fn plans(&self, session: SessionId, phone: &str) -> Result<String, String> {
        self.rings(session, |tell| Wants::Plan(phone.to_owned(), tell))
    }

    fn runs(&self, session: SessionId, phone: &str, line: &str) -> Result<(), String> {
        let (phone, line) = (phone.to_owned(), line.to_owned());
        let (asker, (tell, told)) = (Asker::default(), sync_channel(1));
        let wants = Wants::Run(phone, line, asker.clone(), tell);
        let is_heard = self.0.send((session, wants));
        is_heard.map_err(|_| NO_WINDOW.to_owned())?;
        if let Ok(begun) = told.recv_timeout(ANSWERS_WITHIN) {
            return begun;
        }
        if asker.goes() {
            return Err(SILENT.to_owned());
        }
        told.recv_timeout(BEGINS_WITHIN)
            .unwrap_or_else(|_| Err(PERHAPS.to_owned()))
    }

    fn printed(&self, session: SessionId) -> Option<String> {
        self.rings(session, Wants::Print).ok().flatten()
    }
}

#[derive(Default)]
pub(super) struct Bench {
    window: Option<AnyWindowHandle>,
    _hears: Option<Task<()>>,
}

impl Cockpit {
    pub(crate) fn runs_in_the_window(&mut self, window: &Window) {
        self.wired.bench.window = Some(window.window_handle());
    }

    pub(in crate::cockpit) fn opens_the_workshop(&mut self, cx: &Context<Self>) {
        let Some(toolbox) = &self.devices.toolbox else {
            return;
        };
        let (bell, mut rings) = unbounded_channel();
        toolbox.use_workshop(Arc::new(Bell(bell)));
        self.wired.bench._hears = Some(cx.spawn(async move |this, cx| {
            while let Some((session, wants)) = rings.recv().await {
                let window = this.read_with(cx, |this, _| this.wired.bench.window);
                let Ok(Some(window)) = window else {
                    continue;
                };
                let _ = window.update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.serves(session, wants, window, cx))
                });
            }
        }));
    }

    fn serves(
        &mut self,
        session: SessionId,
        wants: Wants,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match wants {
            Wants::Plan(phone, tell) => {
                let _ = tell.send(self.line_for(session, &phone, cx));
            }
            Wants::Run(phone, shown, asker, tell) => {
                if !asker.is_taken() {
                    return;
                }
                let begun = self.line_for(session, &phone, cx).and_then(|line| {
                    let is_the_same = line == shown;
                    let begins = is_the_same && self.run_dev(session, window, cx);
                    begins.then_some(()).ok_or_else(|| CHANGED.to_owned())
                });
                let _ = tell.send(begun);
            }
            Wants::Print(tell) => {
                let terminals = self.terminals.read(cx);
                let tab = terminals.named(session, RUN_TAB);
                let _ = tell.send(Ok(tab.and_then(|tab| tab.view.read(cx).whole_text())));
            }
        }
    }

    fn line_for(
        &self,
        session: SessionId,
        phone: &str,
        cx: &Context<Self>,
    ) -> Result<String, String> {
        let refused = |why: &str| Err(why.to_owned());
        let chosen = self.chosen_device(session, cx);
        if chosen.is_none_or(|on| on.device != phone) {
            return refused(ANOTHER_PHONE);
        }
        let snag = self.wired.roll.find(phone).and_then(Phone::stopped_by);
        if let Some(snag) = snag {
            return refused(snag.told());
        }
        match self.run_state(session, cx) {
            RunState::NoCommand => refused(NO_COMMAND),
            RunState::Unreviewed => refused(NOT_APPROVED),
            RunState::Running(_) => refused(RUNS_ALREADY),
            RunState::Idle(_) => {
                let line = self.aimed_run(session, cx);
                line.ok_or_else(|| NO_COMMAND.to_owned())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    fn rung() -> (thread::JoinHandle<Result<(), String>>, Asker, Answer<()>) {
        let (bell, mut rings) = unbounded_channel();
        let runs = move || Bell(bell).runs(SessionId::new(), "ios:1", "flutter run");
        let asks = thread::spawn(runs);
        match rings.blocking_recv() {
            Some((_, Wants::Run(_, _, asker, tell))) => (asks, asker, tell),
            _ => panic!("nobody wants a run"),
        }
    }

    #[test]
    fn a_run_nobody_waits_for_any_more_does_not_begin() {
        let (asks, asker, _tell) = rung();
        assert_eq!(asks.join().unwrap(), Err(SILENT.to_owned()));
        assert!(!asker.is_taken());
    }

    #[test]
    fn a_run_that_began_in_time_is_waited_for() {
        let (asks, asker, tell) = rung();
        assert!(asker.is_taken());
        thread::sleep(ANSWERS_WITHIN + Duration::from_millis(300));
        assert!(!asks.is_finished());
        tell.send(Ok(())).unwrap();
        assert_eq!(asks.join().unwrap(), Ok(()));
    }
}
