use std::path::PathBuf;
use std::sync::Arc;

use ade_core::time;
use ade_terminal::{SpawnOptions, Terminal};
use chrono::TimeDelta;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Task};

use super::{Link, TerminalView, palette};
use crate::terminals::Seat;

const AT_ONCE: TimeDelta = TimeDelta::seconds(2);

pub(super) struct Failure {
    pub(super) reason: String,
    pub(super) missing: Option<PathBuf>,
}

impl Failure {
    fn of(reason: String, folder: Option<PathBuf>) -> Self {
        Self {
            reason,
            missing: folder.filter(|folder| !folder.is_dir()),
        }
    }
}

struct NotShown {
    terminal: Option<Terminal>,
    is_ours: bool,
    host: Option<Arc<ade_host::Link>>,
}

impl NotShown {
    fn shown(&mut self) -> Option<Terminal> {
        self.terminal.take()
    }
}

impl Drop for NotShown {
    fn drop(&mut self) {
        let stays = self
            .host
            .as_ref()
            .is_some_and(|it| it.are_all_left_working());
        let is_to_end = self.is_ours && !stays;
        if let Some(terminal) = self.terminal.as_ref().filter(|_| is_to_end) {
            terminal.ends();
        }
    }
}

impl TerminalView {
    pub(super) fn pump(seat: Seat, options: SpawnOptions, cx: &mut Context<Self>) -> Task<()> {
        let spawn = cx.background_spawn(async move {
            let (is_ours, host) = (!seat.was_found(), seat.host());
            let folder = options.working_directory.clone();
            let opened = seat.opens(options).await;
            let (terminal, events) = opened.map_err(|reason| Failure::of(reason, folder))?;
            let terminal = NotShown {
                terminal: Some(terminal),
                is_ours,
                host,
            };
            Ok::<_, Failure>((terminal, events))
        });
        cx.spawn(async move |this, cx| {
            let (mut terminal, mut events) = match spawn.await {
                Ok(started) => started,
                Err(error) => {
                    this.update(cx, |this, cx| this.fail(error, cx)).ok();
                    return;
                }
            };
            if let Some(terminal) = terminal.shown()
                && this
                    .update(cx, |this, cx| this.attach(terminal, cx))
                    .is_err()
            {
                return;
            }
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while let Ok(next) = events.try_recv() {
                    batch.push(next);
                }
                if this.update(cx, |this, cx| this.receive(batch, cx)).is_err() {
                    break;
                }
            }
        })
    }

    pub(crate) fn ends(&self) {
        match (&self.link, &self.spare) {
            (Link::Live(terminal), _) => {
                terminal.ends();
            }
            (Link::Starting, Some((seat, _))) => seat.ends(),
            _ => {}
        }
    }

    pub(super) fn takes_the_colours(&mut self, cx: &mut Context<Self>) {
        let palette = palette::palette(cx);
        if let Link::Live(terminal) = &self.link {
            terminal.set_palette(palette);
        }
        let spare = self.spare.take();
        self.spare = spare.map(|(seat, options)| (seat, options.with_palette(palette)));
        self.stale = true;
        cx.notify();
    }

    fn never_ran(&self) -> bool {
        let lived = time::now() - self.launched_at;
        self.signal.is_some() && self.last_lines(1).is_none() && lived <= AT_ONCE
    }

    pub(crate) fn starts_again(&mut self, cx: &mut Context<Self>) -> bool {
        if self.was_found || self.is_let_go || !self.never_ran() {
            return false;
        }
        let Some((seat, options)) = self.spare.take() else {
            return false;
        };
        tracing::warn!(
            number = self.signal,
            "a signal ended a program before its first word, it is started once more"
        );
        self.link = Link::Starting;
        self.launched_at = time::now();
        self.exit = None;
        self.signal = None;
        self.has_printed = false;
        self.snapshot = None;
        self.stale = true;
        self._pump = Self::pump(seat, options, cx);
        cx.notify();
        true
    }
}
