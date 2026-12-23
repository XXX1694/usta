mod compose;
mod list;
mod stage;

use ade_bridge::readiness::{Readiness, Step};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FocusHandle, ScrollHandle, SharedString, Subscription,
    Task, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::demo;
use crate::fill;
use crate::readiness::mend;
use crate::readiness::words::{self, Stands, Told};
use crate::shortcuts::AddProject;
use crate::tokens::Type;
use crate::words::Words as _;
use crate::{ids, page, projects};

const KEEP: &str = "home-welcome-kept";
const CHOOSE: &str = "Choose a folder";
const PROJECT: &str = "Choose a project";
const PROJECT_NOTE: &str = "The folder with your code. An empty one is fine too.";
const DEMO: &str = "See a demo";
const MESSAGE: &str = "In your own words";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shape {
    #[default]
    List,
    Stage,
    Compose,
}

fn shape() -> Shape {
    #[cfg(debug_assertions)]
    match std::env::var("USTA_FIRST_RUN").as_deref() {
        Ok("b") => return Shape::Stage,
        Ok("c") => return Shape::Compose,
        _ => {}
    }
    Shape::default()
}

pub(super) struct Welcome {
    cockpit: Entity<Cockpit>,
    message: Entity<TextareaState>,
    first: FocusHandle,
    scroll: ScrollHandle,
    empty: bool,
    _looked: Task<()>,
    _subscriptions: [Subscription; 2],
}

pub(super) fn welcome(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let cockpit = cockpit.clone();
    window
        .use_keyed_state(KEEP, cx, |window, cx| Welcome::new(cockpit, window, cx))
        .into_any_element()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Claude,
    Account,
    Project,
}

fn next(readiness: &Readiness, project: bool) -> Next {
    match readiness.next_step() {
        Some(Step::Install | Step::Update) => Next::Claude,
        Some(Step::SignIn | Step::SignInToConsole) => Next::Account,
        None if project && !readiness.is_ready() => Next::Claude,
        None => Next::Project,
    }
}

impl Welcome {
    fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let message = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(MESSAGE)
                .submit_on_enter(true)
        });
        Self {
            _subscriptions: [
                cx.observe_in(&cockpit, window, |this, _, window, cx| {
                    this.follow(window, cx);
                }),
                cx.subscribe(&message, |_, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            ],
            cockpit,
            message,
            first: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            empty: false,
            _looked: Task::ready(()),
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.begin_when_ready(window, cx));
        cx.notify();
    }

    fn command(&self, told: &Told, cx: &App) -> Option<Div> {
        mend::command(told, self.cockpit.read(cx).readiness(), cx)
    }

    fn act(&self, id: &'static str, told: &Told, leads: bool, cx: &App) -> Option<Button> {
        let button = mend::act(id, told, &self.cockpit, cx)?;
        Some(match leads {
            true => button.commit(false, cx).track_focus(&self.first),
            false => button.offered(cx.theme().foreground, cx),
        })
    }

    fn other_way(&self, told: &Told, cx: &App) -> Option<Button> {
        mend::other_way(ids::WELCOME_CONSOLE, told, &self.cockpit, cx)
    }

    fn choose(&self, leads: bool, cx: &Context<Self>) -> Button {
        let cockpit = self.cockpit.clone();
        let button = Button::new(ids::HOME_START).label(CHOOSE);
        let button = if leads {
            button.commit(false, cx).track_focus(&self.first)
        } else {
            button.offered(cx.theme().foreground, cx)
        };
        button
            .tooltip_with_action("Add project", &AddProject, None)
            .on_click(move |_, window, cx| {
                choose_folder(&cockpit, window, cx);
            })
    }

    fn demo(&self, cx: &App) -> Option<Button> {
        demo::can_be_seen(cx).then(|| {
            Button::new(ids::WELCOME_DEMO)
                .label(DEMO)
                .word(cx.theme().muted_foreground, cx)
                .on_click(|_, window, cx| demo::enter(window, cx))
        })
    }

    fn told(&self, cx: &App) -> (Told, Told, Next) {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.readiness();
        let project = cockpit.first_project().is_some();
        (
            words::claude(known),
            words::account(known),
            next(known, project),
        )
    }
}

fn choose_folder(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let chooser = cockpit.clone();
    projects::pick(cockpit, window, cx, move |project, window, cx| {
        chooser.update(cx, |cockpit, cx| {
            cockpit.choose_first_project(project, cx);
            cockpit.begin_when_ready(window, cx);
        });
    });
}

fn sign(stands: Stands, cx: &App) -> AnyElement {
    use gpui_kit::assets::IconName;

    use crate::widgets::row_icon;

    match stands {
        Stands::Ready => row_icon(IconName::Check)
            .text_color(cx.theme().success)
            .into_any_element(),
        Stands::Looking => row_icon(IconName::Ellipsis)
            .text_color(cx.theme().muted_foreground)
            .into_any_element(),
        Stands::Missing => row_icon(IconName::Circle)
            .text_color(cx.theme().foreground)
            .into_any_element(),
        Stands::Later => row_icon(IconName::Circle)
            .text_color(fill::off())
            .into_any_element(),
    }
}

fn quiet_line(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

impl Render for Welcome {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if window.focused(cx).is_none() {
            self.first.focus(window, cx);
        }
        let body = match shape() {
            Shape::List => self.list(cx),
            Shape::Stage => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.arrive_alone(cx));
                self.stage(cx)
            }
            Shape::Compose => self.compose(window, cx),
        };
        div()
            .id(ids::HOME_WELCOME)
            .size_full()
            .child(page::scrolled(ids::HOME_SCROLL, &self.scroll, body, cx))
            .test_support()
    }
}
