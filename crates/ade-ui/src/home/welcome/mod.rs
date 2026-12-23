pub(crate) mod path;
mod stage;

use std::time::Duration;

use ade_bridge::readiness::Step;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, ExternalPaths, FocusHandle, ScrollHandle, Subscription, Task,
    TestSupportExt, Window, div, transparent_black,
};

use self::path::Path;
use crate::cockpit::Cockpit;
use crate::hints::Stirred;
use crate::readiness::words::{self, Stands, Told};
use crate::{ids, page, projects};

const KEEP: &str = "home-welcome-kept";
const PROJECT: &str = "Choose a project";
const PROJECT_NOTE: &str = "The folder with your code. An empty one is fine too.";
const PATIENT_AFTER: Duration = Duration::from_millis(700);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Now {
    Claude,
    Account,
    Project,
}

pub(super) struct Welcome {
    cockpit: Entity<Cockpit>,
    first: FocusHandle,
    scroll: ScrollHandle,
    path: Path,
    patient: bool,
    stirred: Stirred<Now>,
    _patience: Task<()>,
    _cockpit: Subscription,
}

pub(super) fn welcome(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let cockpit = cockpit.clone();
    window
        .use_keyed_state(KEEP, cx, |window, cx| Welcome::new(cockpit, window, cx))
        .into_any_element()
}

fn now(cockpit: &Cockpit) -> Now {
    let readiness = cockpit.readiness();
    match readiness.next_step() {
        Some(Step::Install | Step::Update) => Now::Claude,
        Some(_) if cockpit.goes_on_without_an_account() => Now::Project,
        Some(Step::SignIn | Step::SignInToConsole) => Now::Account,
        None if readiness.is_ready() => Now::Project,
        None if readiness.claude.installed().is_some() => Now::Account,
        None => Now::Claude,
    }
}

fn the_project() -> Told {
    Told::missing(PROJECT, PROJECT_NOTE)
}

impl Welcome {
    fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = Path::of(cockpit.read(cx));
        Self {
            _cockpit: cx.observe_in(&cockpit, window, |this, _, window, cx| {
                this.follow(window, cx);
            }),
            cockpit,
            first: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            path,
            patient: false,
            stirred: Stirred::default(),
            _patience: cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PATIENT_AFTER).await;
                this.update(cx, |this, cx| {
                    this.patient = true;
                    cx.notify();
                })
                .ok();
            }),
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.begin_when_ready(window, cx));
        let path = Path::of(self.cockpit.read(cx));
        self.path.follow(path, cx);
        cx.notify();
    }

    fn told(&self, cx: &App) -> (Now, Told) {
        let cockpit = self.cockpit.read(cx);
        let readiness = cockpit.readiness();
        let now = now(cockpit);
        let told = match now {
            Now::Claude => words::claude(readiness),
            Now::Account => words::account(readiness),
            Now::Project => the_project(),
        };
        (now, told)
    }

    fn dropped(&mut self, dropped: &ExternalPaths, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(folder) = dropped.paths().first() {
            projects::begin(&self.cockpit, folder.clone(), window, cx);
        }
    }
}

impl Render for Welcome {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if window.focused(cx).is_none() {
            self.first.focus(window, cx);
        }
        let ring = cx.theme().ring;
        let (now, told) = self.told(cx);
        let looks = told.stands == Stands::Looking && told.note.is_none() && !self.patient;
        let stage = self.stage(now, (!looks).then_some(told), window, cx);
        div()
            .id(ids::HOME_WELCOME)
            .size_full()
            .border_1()
            .border_color(transparent_black())
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(ring))
            .on_drop(cx.listener(Self::dropped))
            .child(self.stirred.watch(now, cx.entity()))
            .child(page::scrolled(ids::HOME_SCROLL, &self.scroll, stage, cx))
            .test_support()
    }
}
