use std::mem;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_files::{Basis, Clash, Opened, Spans};
use gpui_kit::component::input::Rope;
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::{Document, back_in};
use crate::editor::reasons::Reason;
use crate::editor::settle::{self, After, Pick, Site};
use crate::motion::now;

const SETTLED_STANDS: Duration = Duration::from_secs(4);
pub(super) const PAUSE: Duration = Duration::from_millis(120);
const NOT_AT_ONCE: Duration = Duration::from_millis(500);
const MOST_STEPS_BACK: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Clash,
    WrittenOver,
}

#[derive(Clone)]
struct Dispute {
    theirs: Opened,
    sites: Vec<Site>,
    is_too_large: bool,
    is_asked_to_save: bool,
    may_be_answered_at: Instant,
    has_choices: bool,
    leads_to_a_merge: bool,
}

pub(super) struct Lost {
    pub(super) sites: Vec<Site>,
    pub(super) is_as_before: bool,
    pub(super) is_shown: bool,
}

struct Earlier {
    text: Rope,
    basis: Basis,
    dispute: Dispute,
}

#[derive(Default)]
pub(super) struct Contest {
    dispute: Option<Dispute>,
    pub(super) lost: Option<Lost>,
    pub(super) at: usize,
    pub(super) stands_for: Option<Rope>,
    pub(super) typed_at: Option<Instant>,
    pub(super) waits_for_quiet: Option<Task<()>>,
    earlier: Vec<Earlier>,
    meets_again: Option<Task<()>>,
    settled: Option<Task<()>>,
    is_asked_to_save: bool,
}

impl Contest {
    pub(super) fn is_with(&self, theirs: &Opened) -> bool {
        let known = self.dispute.as_ref();
        known.is_some_and(|known| known.theirs.stamp.same_text(&theirs.stamp))
    }

    pub(super) fn is_waiting(&self) -> bool {
        let is_over = self.lost.as_ref().is_some_and(|lost| lost.is_as_before);
        self.dispute.is_some() || is_over
    }

    pub(super) fn is_settled_in_part(&self) -> bool {
        let dispute = self.dispute.as_ref();
        dispute.is_some_and(|dispute| dispute.has_choices)
    }

    pub(super) fn carries(&mut self, edits: &Spans, text: Rope) {
        for site in self.sites_mut() {
            site.place = edits.carry(site.place.start)..edits.carry(site.place.end);
        }
        self.stands_for = Some(text);
    }

    pub(super) fn waits_to_be_saved(&mut self) {
        self.is_asked_to_save = true;
    }

    pub(super) fn is_to_be_saved(&self) -> bool {
        self.is_asked_to_save
    }

    pub(super) fn was_asked_to_save(&mut self) -> bool {
        mem::take(&mut self.is_asked_to_save)
    }

    pub(super) fn leads_to_a_merge(&mut self) {
        if let Some(dispute) = &mut self.dispute {
            dispute.leads_to_a_merge = true;
        }
    }

    pub(super) fn closes(&mut self) {
        self.dispute = None;
        self.meets_again = None;
        self.earlier.clear();
    }

    pub(super) fn reasons(&self) -> impl Iterator<Item = Reason> {
        let dispute = self.dispute.as_ref().map(|dispute| {
            let places = dispute.sites.len();
            match dispute {
                Dispute {
                    is_asked_to_save: true,
                    ..
                } => Reason::ChooseFirst(places),
                Dispute {
                    is_too_large: true, ..
                } => Reason::ClashOfLargeFiles,
                _ => Reason::Clash {
                    at: self.at.min(places.saturating_sub(1)),
                    places,
                },
            }
        });
        let lost = self.lost.as_ref().map(|lost| {
            let places = lost.sites.len();
            match lost.is_as_before {
                true => Reason::WrittenOver {
                    at: self.at.min(places.saturating_sub(1)),
                    places,
                },
                false => Reason::Rewritten(places),
            }
        });
        let settled = self.settled.as_ref().map(|_| Reason::Settled);
        [dispute, lost, settled].into_iter().flatten()
    }

    pub(super) fn shown(&self) -> Option<(Kind, &[Site])> {
        match (&self.dispute, &self.lost) {
            (Some(dispute), _) if !dispute.is_too_large => Some((Kind::Clash, &dispute.sites)),
            (None, Some(lost)) if lost.is_shown => Some((Kind::WrittenOver, &lost.sites)),
            _ => None,
        }
    }

    pub(super) fn sites_mut(&mut self) -> impl Iterator<Item = &mut Site> {
        let dispute = self.dispute.iter_mut().flat_map(|it| &mut it.sites);
        let lost = self.lost.iter_mut().flat_map(|it| &mut it.sites);
        dispute.chain(lost)
    }
}

pub(super) fn carried(sites: Vec<Site>, from: &str, to: &str) -> Vec<Site> {
    if from == to {
        return sites;
    }
    let edits = Spans::between(from, to);
    let carry = |site: Site| Site {
        place: edits.carry(site.place.start)..edits.carry(site.place.end),
        ..site
    };
    sites.into_iter().map(carry).collect()
}

impl Document {
    pub(super) fn disputes(
        &mut self,
        theirs: Opened,
        clash: &Clash,
        ours: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = self.field() else {
            return;
        };
        let known = field.read(cx).text().clone();
        let text = known.to_string();
        let sites = settle::sites_of(clash);
        let changes_under_the_hand = self.contest.dispute.is_some();
        self.contest.dispute = Some(Dispute {
            theirs,
            sites: carried(sites, ours, &text),
            is_too_large: settle::is_too_large(clash),
            is_asked_to_save: self.contest.was_asked_to_save(),
            has_choices: false,
            leads_to_a_merge: false,
            may_be_answered_at: match changes_under_the_hand {
                true => now(cx) + NOT_AT_ONCE,
                false => now(cx),
            },
        });
        self.contest.stands_for = Some(known);
        self.contest.settled = None;
        self.contest.at = 0;
        self.waits_for_quiet(cx);
    }

    pub(super) fn is_kept_from_saving(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(dispute) = &mut self.contest.dispute else {
            return false;
        };
        dispute.is_asked_to_save = true;
        cx.notify();
        true
    }

    pub(super) fn meets_again_soon(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.contest.dispute.is_none() {
            return;
        }
        let handle = window.window_handle();
        self.contest.meets_again = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            back_in(&this, handle, cx, |this, window, cx| {
                this.asks_for(None, window, cx);
            });
        }));
    }

    pub fn picks(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        let dispute = self.contest.dispute.as_ref();
        if dispute.is_some_and(|dispute| now(cx) >= dispute.may_be_answered_at) {
            self.asks_for(Some(pick), window, cx);
        }
    }

    fn asks_for(&mut self, pick: Option<Pick>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(dispute), Some(page)) = (&self.contest.dispute, self.page()) else {
            return;
        };
        let theirs = Arc::clone(&dispute.theirs.text);
        let (basis, asked) = (page.basis.clone(), page.field.read(cx).text().clone());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let stands = self.stands;
        let after = cx.background_spawn({
            let (asked, pick) = (asked.clone(), pick.clone());
            async move {
                let ours = asked.to_string();
                let after = match &pick {
                    Some(pick) => settle::settled(&basis.text, &ours, &theirs, pick)?,
                    None => settle::met_again(&basis.text, &ours, &theirs),
                };
                let (After::Open { text, .. } | After::Closed(text)) = &after;
                let edits = Spans::between(&ours, text);
                if pick.is_some() && !edits.is_empty() {
                    disk.puts_aside(&path, &basis, &ours);
                }
                Some((after, edits))
            }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let Some((after, edits)) = after.await else {
                return;
            };
            back_in(&this, handle, cx, |this, window, cx| {
                let field = this.field();
                let is_the_same = field.is_some_and(|field| *field.read(cx).text() == asked);
                let is_old = this.stands != stands || !is_the_same;
                match (is_old, pick) {
                    (false, pick) => this.stands_after(after, &edits, pick.is_some(), window, cx),
                    (true, Some(Pick::All(choice))) => this.picks(Pick::All(choice), window, cx),
                    (true, _) => this.meets_again_soon(window, cx),
                }
            });
        })
        .detach();
    }

    fn stands_after(
        &mut self,
        after: After,
        edits: &Spans,
        is_picked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(dispute), Some(page)) = (self.contest.dispute.clone(), self.page()) else {
            return;
        };
        let (field, basis) = (page.field.clone(), page.basis.clone());
        if is_picked && !edits.is_empty() {
            self.contest.earlier.push(Earlier {
                text: field.read(cx).text().clone(),
                basis: basis.clone(),
                dispute: dispute.clone(),
            });
            let most = self.contest.earlier.len().saturating_sub(MOST_STEPS_BACK);
            self.contest.earlier.drain(..most);
        }
        let leads_to_a_merge = dispute.leads_to_a_merge;
        let goes_on = match after {
            After::Open { base, sites, .. } => {
                let known = &dispute.sites;
                let sites = sites.into_iter().map(|site| {
                    let same = known.iter().find(|it| it.other == site.other);
                    Site {
                        is_touched: same.is_some_and(|it| it.is_touched),
                        is_unfolded: same.is_some_and(|it| it.is_unfolded),
                        ..site
                    }
                });
                let sites: Vec<Site> = sites.collect();
                self.contest.at = self.contest.at.min(sites.len().saturating_sub(1));
                let mut basis = basis;
                if *basis.text != *base {
                    basis.text = base.into();
                    self.stands_on(basis);
                }
                Some(Dispute {
                    sites,
                    is_asked_to_save: dispute.is_asked_to_save && !is_picked,
                    has_choices: dispute.has_choices || is_picked,
                    ..dispute
                })
            }
            After::Closed(_) => {
                self.stands_on(Basis::found(&dispute.theirs));
                None
            }
        };
        let is_over = goes_on.is_none();
        self.contest.dispute = None;
        self.brings(edits, window, cx);
        self.contest.dispute = goes_on;
        if is_picked || is_over {
            self.changed(cx);
        }
        if is_picked && !is_over && self.is_of_a_merge() {
            self.goes_to_a_site(0, cx);
        }
        match is_over {
            true if leads_to_a_merge => self.looks(window, cx),
            true if self.is_of_a_merge() => self.save(window, cx),
            true if self.is_edited => self.tells_it_is_settled(cx),
            _ => {}
        }
        cx.notify();
    }

    fn tells_it_is_settled(&mut self, cx: &mut Context<Self>) {
        self.contest.settled = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLED_STANDS).await;
            this.update(cx, |this, cx| {
                this.contest.settled = None;
                cx.notify();
            })
            .ok();
        }));
    }

    pub(super) fn steps_back(&mut self, text: &Rope) {
        let is_here = |earlier: &mut Earlier| earlier.text == *text;
        let Some(Earlier { basis, dispute, .. }) = self.contest.earlier.pop_if(is_here) else {
            return;
        };
        self.stands_on(basis);
        self.contest.dispute = Some(dispute);
        self.contest.stands_for = Some(text.clone());
        self.contest.settled = None;
    }
}
