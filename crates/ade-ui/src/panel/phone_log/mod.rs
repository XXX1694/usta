mod give;
mod shown;
mod view;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{SessionId, find_program};
use ade_devices::Program;
use ade_devices::android::Sdk;
use ade_devices::logbook::{Book, Entry, Filter, Journal, Level, State, reports_of};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, FollowMode, ListAlignment, ListState, Subscription, Task, Window};

use self::shown::Shown;
use crate::cockpit::{Cockpit, LogSource};
use crate::terminals::RUN_TAB;
use crate::text_size;
use crate::theme::layout;
use crate::tokens::waits;

const TURNS_EVERY: Duration = waits::A_LOG_TURNS;
const AFTER_THE_LOG: u64 = 1 << 62;
const XCRUN: &str = "xcrun";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Crashes {
    #[default]
    NotAsked,
    Read,
    None,
    NotRead,
    Here,
}

pub struct PhoneLog {
    cockpit: Entity<Cockpit>,
    of: Option<(SessionId, LogSource)>,
    is_open: bool,
    shown: Shown,
    state: State,
    journal: Option<Arc<Journal>>,
    reports: Vec<Entry>,
    crashes: Crashes,
    sought: Entity<InputState>,
    rows: ListState,
    reads: Option<Task<()>>,
    asks: Option<Task<()>>,
    given: Option<Task<()>>,
    _typed: Subscription,
}

fn read_by_a_console(text: &str) -> Vec<Entry> {
    let mut book = Book::default();
    text.lines().for_each(|line| book.console(line));
    book.entries()
}

fn told_of_reports(xcrun: Option<PathBuf>, asked: &Asked) -> Option<Vec<Entry>> {
    let xcrun = Program::at(xcrun?);
    let app = (asked.app.as_str(), asked.bundle.as_deref());
    let reports = reports_of(&xcrun, &asked.device, app, &asked.folder)
        .map_err(|error| tracing::warn!(%error, "the crashes of an iPhone were not read"))
        .ok()?;
    let entries = (AFTER_THE_LOG..)
        .zip(reports)
        .map(|(number, report)| Entry {
            number,
            at: report.at.into(),
            level: Level::Fatal,
            tag: asked.app.as_str().into(),
            text: format!("{} ({})", report.why, report.file.display()).into(),
            is_a_crash: true,
        });
    Some(entries.collect())
}

struct Asked {
    device: String,
    app: String,
    bundle: Option<String>,
    folder: PathBuf,
}

impl PhoneLog {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sought = cx.new(|cx| InputState::new(window, cx));
        let typed = cx.subscribe(&sought, |this, sought, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let sought = sought.read(cx).value().to_string();
                let least = this.shown.filter.least;
                this.narrows(Filter { least, sought }, cx);
            }
        });
        let rows = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        rows.set_follow_mode(FollowMode::Tail);
        text_size::keeps_its_rows_whole(&rows, cx);
        Self {
            cockpit,
            of: None,
            is_open: false,
            shown: Shown::default(),
            state: State::default(),
            journal: None,
            reports: Vec::new(),
            crashes: Crashes::default(),
            sought,
            rows,
            reads: None,
            asks: None,
            given: None,
            _typed: typed,
        }
    }

    pub(super) fn is_about(&mut self, of: Option<(SessionId, LogSource)>, cx: &mut Context<Self>) {
        if self.of == of {
            return;
        }
        self.of = of;
        self.begins_anew(cx);
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn turn(&mut self, cx: &mut Context<Self>) {
        self.is_open = !self.is_open;
        self.begins_anew(cx);
    }

    fn begins_anew(&mut self, cx: &mut Context<Self>) {
        self.reads = None;
        self.journal = None;
        self.asks = None;
        self.reports.clear();
        self.crashes = Crashes::default();
        self.state = State::default();
        self.takes(Vec::new(), cx);
        if self.is_open {
            self.reads = self.of.clone().map(|(session, source)| match source {
                LogSource::Phone { serial, app } => Self::follows(serial, app, cx),
                LogSource::Console { .. } => Self::reads_a_console(session, cx),
            });
        }
        cx.notify();
    }

    fn follows(serial: String, app: String, cx: &Context<Self>) -> Task<()> {
        let starts = cx.background_spawn(async move {
            let journal = Sdk::locate().and_then(|sdk| Journal::of_an_app(&sdk, &serial, &app));
            journal.map(Arc::new)
        });
        cx.spawn(async move |this, cx| {
            let journal = match starts.await {
                Ok(journal) => journal,
                Err(error) => {
                    tracing::warn!(%error, "the log of a phone did not start");
                    let _ = this.update(cx, |this, cx| {
                        this.state = State::Lost;
                        cx.notify();
                    });
                    return;
                }
            };
            let _ = this.update(cx, |this, _| this.journal = Some(Arc::clone(&journal)));
            let mut page = None;
            loop {
                let now = journal.pages();
                if page != Some(now) {
                    page = Some(now);
                    let read = Arc::clone(&journal);
                    let entries = cx.background_spawn(async move { read.entries() }).await;
                    let state = journal.state();
                    let told = this.update(cx, |this, cx| {
                        this.state = state;
                        this.takes(entries, cx);
                    });
                    if told.is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(TURNS_EVERY).await;
            }
        })
    }

    fn reads_a_console(session: SessionId, cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut known = String::new();
            loop {
                let printed = this.update(cx, |this, cx| {
                    let terminals = this.cockpit.read(cx).terminals().read(cx);
                    let tab = terminals.named(session, RUN_TAB)?;
                    tab.view.read(cx).whole_text()
                });
                let Ok(printed) = printed else {
                    return;
                };
                if let Some(printed) = printed.filter(|printed| *printed != known) {
                    known.clone_from(&printed);
                    let reading = async move { read_by_a_console(&printed) };
                    let entries = cx.background_spawn(reading).await;
                    let told = this.update(cx, |this, cx| {
                        this.state = State::Follows;
                        this.takes(entries, cx);
                    });
                    if told.is_err() {
                        return;
                    }
                }
                cx.background_executor().timer(TURNS_EVERY).await;
            }
        })
    }

    pub fn takes(&mut self, mut entries: Vec<Entry>, cx: &mut Context<Self>) {
        entries.extend(self.reports.iter().cloned());
        let moved = self.shown.takes(entries);
        self.rows.splice(0..moved.gone, 0);
        let kept = self.rows.item_count();
        self.rows.splice(kept..kept, moved.added);
        if self.rows.item_count() != self.shown.lines.len() {
            self.rows.reset(self.shown.lines.len());
        }
        cx.notify();
    }

    fn narrows(&mut self, filter: Filter, cx: &mut Context<Self>) {
        if self.shown.narrows(filter) {
            self.rows.reset(self.shown.lines.len());
            self.rows.set_follow_mode(FollowMode::Tail);
            self.rows.scroll_to_end();
            cx.notify();
        }
    }

    pub fn show_from(&mut self, least: Level, cx: &mut Context<Self>) {
        let sought = self.shown.filter.sought.clone();
        self.narrows(Filter { least, sought }, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.reports.clear();
        self.crashes = Crashes::default();
        if let Some(journal) = &self.journal {
            journal.clear();
        }
        self.takes(Vec::new(), cx);
    }

    pub fn lines(&self) -> &[Entry] {
        &self.shown.lines
    }

    pub fn choose(&mut self, number: u64, goes_on: bool, cx: &mut Context<Self>) {
        self.shown.choose_from(number, goes_on);
        cx.notify();
    }

    fn may_have_crashes(&self) -> bool {
        let source = self.of.as_ref().map(|(_, source)| source);
        matches!(
            source,
            Some(LogSource::Console {
                iphone: Some(_),
                ..
            })
        )
    }

    fn asks_for_crashes(&mut self, cx: &mut Context<Self>) {
        let Some((
            session,
            LogSource::Console {
                app,
                bundle,
                iphone,
            },
        )) = self.of.clone()
        else {
            return;
        };
        let folder = self.cockpit.read(cx).folder_of_crashes(session);
        let (Some(device), Some(folder)) = (iphone, folder) else {
            return;
        };
        let asked = Asked {
            device,
            app,
            bundle,
            folder,
        };
        let asking =
            cx.background_spawn(async move { told_of_reports(find_program(XCRUN, &[]), &asked) });
        self.crashes = Crashes::Read;
        self.asks = Some(cx.spawn(async move |this, cx| {
            let reports = asking.await;
            let _ = this.update(cx, |this, cx| this.hears_of_crashes(reports, cx));
        }));
        cx.notify();
    }

    pub fn hears_of_crashes(&mut self, reports: Option<Vec<Entry>>, cx: &mut Context<Self>) {
        self.crashes = match &reports {
            None => Crashes::NotRead,
            Some(reports) if reports.is_empty() => Crashes::None,
            Some(_) => Crashes::Here,
        };
        self.reports = reports.unwrap_or_default();
        let log = self.shown.of_the_log(AFTER_THE_LOG);
        self.takes(log, cx);
    }
}
