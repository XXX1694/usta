use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_bridge::readiness::{
    Account, ClaudeCode, Method, Places, Programs, Readiness, Step, Untold, account_question,
    asking_for_others, programs_question, read_account, read_programs,
};
use ade_core::time;
use ade_terminal::Answer;
use gpui_kit::{App, AsyncApp, Context, Entity, Subscription, Task, WeakEntity, Window};

use super::{Availability, Cockpit};
use crate::readiness::step::{self, StepView};
use crate::sight;

const PATIENCE: Duration = Duration::from_secs(10);
const PATIENCE_GROWS: u32 = 6;
const SOON: Duration = Duration::from_secs(3);
const LATER: Duration = Duration::from_secs(15);
const EAGER_FOR: Duration = Duration::from_secs(5 * 60);
const WATCHED_FOR: Duration = Duration::from_secs(30 * 60);
const FRESH_FOR: Duration = Duration::from_secs(10 * 60);
const SHARE_OF_THE_SHELL: u32 = 4;

pub struct Watching {
    _eye: Rc<()>,
}

pub(super) struct Watch {
    known: Readiness,
    is_pretended: bool,
    places: Option<Places>,
    patience: Duration,
    usual_patience: Duration,
    step: WeakEntity<StepView>,
    looking: bool,
    on_request: bool,
    again: bool,
    unheard: bool,
    planned: bool,
    hidden: bool,
    asked_at: Option<Instant>,
    looked_at: Option<Instant>,
    took: Duration,
    eyes: Rc<()>,
    window: Option<[Subscription; 2]>,
    _look: Task<()>,
    _next: Task<()>,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            known: Readiness::default(),
            is_pretended: false,
            places: None,
            patience: PATIENCE,
            usual_patience: PATIENCE,
            step: WeakEntity::new_invalid(),
            looking: false,
            on_request: false,
            again: false,
            unheard: false,
            planned: false,
            hidden: false,
            asked_at: None,
            looked_at: None,
            took: Duration::ZERO,
            eyes: Rc::default(),
            window: None,
            _look: Task::ready(()),
            _next: Task::ready(()),
        }
    }
}

impl Watch {
    pub(super) fn stand_in(self) -> Self {
        Self {
            known: Readiness {
                claude: ClaudeCode::Found(Default::default()),
                account: Account::SignedIn(Method::Subscription(None)),
            },
            is_pretended: true,
            ..self
        }
    }

    fn places(&self) -> Places {
        self.places.clone().unwrap_or_else(|| {
            std::env::home_dir().map_or_else(Places::default, |home| Places::usual(&home))
        })
    }

    fn heard(&mut self, answer: &Answer) {
        let longest = self.usual_patience * PATIENCE_GROWS;
        self.unheard = !answer.finished && self.patience < longest;
        self.patience = match answer.finished {
            true => self.usual_patience,
            false => (self.patience * 2).min(longest),
        };
    }

    fn pause(&self, now: Instant) -> Option<Duration> {
        let idle = self
            .asked_at
            .map(|asked| now.saturating_duration_since(asked))?;
        let pause = match idle {
            idle if idle < EAGER_FOR => SOON,
            idle if idle < WATCHED_FOR => LATER,
            _ => return None,
        };
        Some(pause.max(self.took * SHARE_OF_THE_SHELL))
    }
}

async fn ask(shell: String, question: String, patience: Duration) -> Answer {
    ade_terminal::ask(&shell, &question, patience).unwrap_or_else(|error| {
        tracing::warn!(%error, "the login shell could not be asked");
        Answer::default()
    })
}

impl Cockpit {
    pub fn readiness(&self) -> &Readiness {
        &self.watch.known
    }

    pub fn is_checking_readiness(&self) -> bool {
        self.watch.looking && self.watch.on_request
    }

    pub fn look_for_claude_in(&mut self, places: Places) {
        self.watch.places = Some(places);
    }

    pub fn wait_for_the_shell(&mut self, patience: Duration) {
        self.watch.patience = patience;
        self.watch.usual_patience = patience;
    }

    pub(super) fn open_step(&self, cx: &App) -> Option<Entity<StepView>> {
        let step = self.watch.step.upgrade()?;
        (!step.read(cx).is_gone()).then_some(step)
    }

    pub fn step_screen(&self, cx: &App) -> Option<String> {
        self.watch.step.upgrade()?.read(cx).screen(cx)
    }

    pub fn check_readiness(&mut self, cx: &mut Context<Self>) {
        self.watch.asked_at = Some(cx.background_executor().now());
        self.watch.on_request = true;
        self.look(cx);
        cx.notify();
    }

    pub fn watch_readiness(&mut self, cx: &mut Context<Self>) -> Watching {
        self.watch.asked_at = Some(cx.background_executor().now());
        let watching = Watching {
            _eye: Rc::clone(&self.watch.eyes),
        };
        if self.watch.looked_at.is_some() {
            self.look(cx);
        }
        watching
    }

    pub fn sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.take_step(Step::SignIn, window, cx);
    }

    pub fn install_claude(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = match self.watch.known.claude {
            ClaudeCode::Outdated(_) => Step::Update,
            _ => Step::Install,
        };
        self.take_step(wanted, window, cx);
    }

    pub fn take_step(&mut self, wanted: Step, window: &mut Window, cx: &mut Context<Self>) {
        if self.watch.is_pretended {
            return;
        }
        if let Some(open) = self.open_step(cx) {
            open.update(cx, |open, cx| open.come_forward(window, cx));
            return;
        }
        let start = step::Start {
            step: wanted,
            line: wanted.line(&self.watch.known),
            done: wanted.is_done(&self.watch.known),
            shell: self.terminals.read(cx).shell().to_owned(),
            watching: self.watch_readiness(cx),
        };
        self.watch.step = step::open(&cx.entity(), start, window, cx).downgrade();
    }

    pub fn follow_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.watch.window = Some([
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.window_came_back(cx);
                }
            }),
            cx.observe_window_visibility(window, |this, shows, _, cx| {
                this.watch.hidden = !shows.is_visible();
                sight::tell(shows.is_visible(), cx);
                this.keep_looking(cx);
            }),
        ]);
    }

    fn window_came_back(&mut self, cx: &mut Context<Self>) {
        self.look_at_the_ground(cx);
        self.look_at_the_broken_setups(cx);
        let now = cx.background_executor().now();
        let Some(looked) = self.watch.looked_at else {
            return;
        };
        self.watch.asked_at = Some(now);
        let stale = now.saturating_duration_since(looked) >= FRESH_FOR;
        if stale || !self.watch.known.is_settled() {
            self.look(cx);
        }
    }

    pub(super) fn keep_looking(&mut self, cx: &mut Context<Self>) {
        let busy = self.watch.looking || self.watch.planned;
        let began = self.watch.looked_at.is_some();
        let now = cx.background_executor().now();
        if began && !busy && self.is_awaited() && self.watch.pause(now).is_some() {
            self.look(cx);
        }
    }

    fn is_awaited(&self) -> bool {
        !self.watch.hidden
            && !self.watch.known.is_settled()
            && (self.shows_the_arrival() || Rc::strong_count(&self.watch.eyes) > 1)
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        if self.watch.is_pretended {
            return;
        }
        if self.watch.looking {
            self.watch.again = true;
            return;
        }
        self.watch.looking = true;
        self.watch.planned = false;
        self.watch._next = Task::ready(());
        self.watch._look = cx.spawn(
            async move |this, cx| {
                while let Ok(true) = Self::look_once(&this, cx).await {}
            },
        );
    }

    async fn look_once(this: &WeakEntity<Self>, cx: &mut AsyncApp) -> gpui_kit::Result<bool> {
        let (shell, places, patience) = this.update(cx, |this, cx| {
            this.watch.again = false;
            let shell = this.terminals.read(cx).shell().to_owned();
            (shell, this.watch.places(), this.watch.patience)
        })?;
        let started = cx.background_executor().now();
        let asked = shell.clone();
        let (answer, aside) = cx
            .background_executor()
            .spawn(async move {
                let aside = places.find();
                let others: Vec<&str> = ade_host::known_guests()
                    .iter()
                    .map(|agent| agent.command.as_str())
                    .collect();
                let question = programs_question(aside.as_deref());
                let question = asking_for_others(question, &others);
                (ask(asked, question, patience).await, aside)
            })
            .await;
        let found = read_programs(&answer.lines, answer.finished, aside.as_deref());
        let question = this.update(cx, |this, cx| {
            this.watch.heard(&answer);
            this.learn_programs(found, cx)
        })?;
        if let Some(question) = question {
            let answer = cx
                .background_executor()
                .spawn(ask(shell, question, patience))
                .await;
            let account = read_account(&answer.lines, answer.finished, time::now());
            this.update(cx, |this, cx| {
                this.watch.heard(&answer);
                this.learn_account(account, cx);
            })?;
        }
        this.update(cx, |this, cx| this.looked(started, cx))
    }

    fn looked(&mut self, started: Instant, cx: &mut Context<Self>) -> bool {
        let now = cx.background_executor().now();
        self.watch.looked_at = Some(now);
        self.watch.took = now.saturating_duration_since(started);
        if self.watch.again || self.watch.unheard {
            return true;
        }
        self.watch.looking = false;
        self.plan_the_next(now, cx);
        if std::mem::take(&mut self.watch.on_request) {
            cx.notify();
        }
        false
    }

    fn plan_the_next(&mut self, now: Instant, cx: &mut Context<Self>) {
        let pause = self.watch.pause(now).filter(|_| self.is_awaited());
        self.watch.planned = pause.is_some();
        let Some(pause) = pause else {
            return;
        };
        self.watch._next = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(pause).await;
            this.update(cx, |this, cx| {
                this.watch.planned = false;
                this.keep_looking(cx);
            })
            .ok();
        });
    }

    fn learn_programs(&mut self, found: Programs, cx: &mut Context<Self>) -> Option<String> {
        let codex = found.codex.map_or(self.codex, Availability::from);
        let others = found.others.or_else(|| self.guests.clone());
        if let Some(config) = found.config {
            self.read_greetings_from(Some(config));
        }
        let mut known = self.watch.known.clone();
        if found.claude.is_known() || !known.claude.is_known() {
            known.claude = found.claude;
        }
        let question = known.claude.installed().and_then(account_question);
        match known.claude.installed() {
            Some(installed) => {
                self.terminals
                    .update(cx, |terminals, _| terminals.use_claude(installed));
                self.gives_the_outfit(cx);
            }
            None => known.account = Account::Checking,
        }
        if known.claude.installed().is_some() && question.is_none() {
            known.account = Account::Unknown(Untold::NotAsked);
        }
        if known != self.watch.known || codex != self.codex || others != self.guests {
            self.watch.known = known;
            self.codex = codex;
            self.guests = others;
            cx.notify();
        }
        question
    }

    fn learn_account(&mut self, told: Account, cx: &mut Context<Self>) {
        let known = &mut self.watch.known.account;
        let silent = matches!(told, Account::Unknown(_)) && known.is_known();
        if !silent && *known != told {
            *known = told;
            cx.notify();
        }
    }

    pub(super) fn claude_availability(&self) -> Availability {
        match self.watch.known.claude {
            ClaudeCode::Checking | ClaudeCode::Silent(_) => Availability::Unknown,
            ClaudeCode::Found(_) | ClaudeCode::Outdated(_) => Availability::Found,
            ClaudeCode::Missing | ClaudeCode::Broken => Availability::Missing,
        }
    }
}
