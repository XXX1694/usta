use ade_core::BusRecv;
use gpui_kit::Context;

use super::{Change, Cockpit};
use crate::motion::now;

impl Cockpit {
    pub fn receive(&mut self, mut batch: Vec<BusRecv>, cx: &mut Context<Self>) {
        self.signs_own_words(&mut batch, cx);
        let signed = self.hands_out_signs(&mut batch);
        let mut changes = Vec::new();
        let busy = self.terminals.read(cx).busy_sessions(cx);
        self.state.protect(
            self.in_use()
                .chain(self.earlier.wanted)
                .chain(self.pinned.iter().copied())
                .chain(busy),
        );
        self.looks_at_the_front();
        let mut lagged = false;
        let were_at_work = self.who_is_at_work();
        for message in &batch {
            match message {
                BusRecv::Event(event) => self.state.apply(event, &mut changes),
                BusRecv::Lagged(skipped) => {
                    lagged = true;
                    self.skipped += skipped;
                    tracing::warn!(
                        skipped,
                        total = self.skipped,
                        "the cockpit missed events from the bus"
                    );
                }
                BusRecv::Closed => {}
            }
        }
        for change in &changes {
            if let Change::SessionRemoved(id) = *change {
                self.lets_go_of(id, cx);
            }
            if let Change::TimelineTrimmed(id) = *change {
                self.begins_anew(id);
            }
            if let Change::Session(id) = *change {
                self.wears(id, cx);
            }
            cx.emit(*change);
        }
        self.keeps_the_signs(signed, cx);
        self.follow_devices(&batch, cx);
        self.hear_the_points(&batch, cx);
        self.follow_edits(&batch, now(cx));
        self.hear_the_lines(&batch, cx);
        self.hear_proofs(&batch);
        self.waits_for_proofs(&were_at_work, cx);
        self.hear_what_is_beside(&batch, cx);
        self.hear_prs(&batch, cx);
        self.hear_commits(&batch);
        self.show_the_first_work(cx);
        if changes.contains(&Change::Ways) {
            self.may_open_what_was_tried(cx);
        }
        if changes.contains(&Change::Projects) {
            self.review_hooks(cx);
            self.look_at_the_ground(cx);
        }
        self.hear_answers(&changes);
        self.hears_of_the_phone(&batch, cx);
        self.confirm_modes(&changes, cx);
        self.follow_questions(&changes, cx);
        self.follow_setups(&changes, cx);
        self.follow_git(&changes, cx);
        self.follow_the_queue(&changes, cx);
        self.follow_the_forecast(&changes, cx);
        self.follows_the_lid(cx);
        self.follow_small_jobs(&changes, cx);
        if lagged {
            self.worklines.is_read_anew();
            self.reads_the_last_turns_anew();
            self.resync(cx);
        }
        match lagged {
            true => self.reads_the_last_turns(cx),
            false => self.follows_the_last_turns(&changes, cx),
        }
        if !batch.is_empty() {
            self.follow_earlier(cx);
            self.keep_looking(cx);
            cx.notify();
        }
    }
}
