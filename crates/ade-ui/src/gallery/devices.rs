use std::sync::Arc;

use ade_devices::live::{
    Act, Area, Button, Feed, Grip, Live, Memory, Picture, Side, Source, State,
};
use ade_devices::{DemoPhone, Device as _};
use ade_mcp::{Act as AgentAct, Caller, Deed, News};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Global, SharedString, Window, div};
use tokio::sync::broadcast::{Sender, channel};

use crate::agent_look::sign_of;
use crate::glass::{Glass, Screen};
use crate::tokens::{Type, cursor, size, space, width};

const NARROW: &str = "One of four";
const CURSORS: &str = "Two agents at work";
const AGENTS: [&str; 8] = [
    "qa", "design", "explore", "plan", "review", "tests", "docs", "backend",
];
const PAPER: [u8; 4] = [241, 244, 247, 255];

type Sample = (&'static str, &'static str, (u32, u32), State);

struct Samples {
    screens: Vec<(&'static str, Entity<Screen>)>,
    _feeds: Vec<Feed>,
    _agents: Sender<News>,
}

impl Global for Samples {}

fn samples() -> [Sample; 8] {
    [
        (
            "Starting",
            "ios",
            (1206, 2622),
            State::Starting("Booting iPhone 17 Pro".to_owned()),
        ),
        (
            "The second best source",
            "android",
            (1280, 2856),
            State::Live,
        ),
        (
            "Lost",
            "ios",
            (1170, 2532),
            State::Lost {
                why: "The simulator was shut down.".to_owned(),
                retrying: false,
            },
        ),
        (
            "Went away",
            "android",
            (1280, 2856),
            State::Lost {
                why: "It does not answer. It may have been closed.".to_owned(),
                retrying: true,
            },
        ),
        ("A home button", "ios", (750, 1334), State::Live),
        ("A tablet", "ios", (1668, 2388), State::Live),
        (NARROW, "ios", (1179, 2556), State::Live),
        ("A page", "web", (1280, 800), State::Live),
    ]
}

fn paper(size: (u32, u32)) -> Option<Picture> {
    let stride = size.0 as usize * PAPER.len();
    let mut memory = Memory::blank(stride * size.1 as usize).ok()?;
    memory
        .bytes_mut()
        .copy_from_slice(&PAPER.repeat((size.0 * size.1) as usize));
    Picture::rgba(Arc::new(memory), size, stride).ok()
}

fn source(platform: &str) -> Source {
    let buttons = match platform {
        "ios" => vec![Button::Home, Button::Lock],
        "android" => vec![Button::Back, Button::Home, Button::Recents],
        _ => vec![Button::Back],
    };
    let grip = Grip {
        fingers: 2,
        turns: platform != "web",
        buttons,
        ..Grip::default()
    };
    if platform == "android" {
        Source::instead(
            "Screenshots",
            "The emulator was started without its stream.",
            grip,
        )
    } else {
        Source::best("A sample", grip)
    }
}

fn at_work() -> [AgentAct; 2] {
    let act = |id, name: &str, deed, top, words: &str| AgentAct {
        id,
        screen: CURSORS.to_owned(),
        by: Caller {
            agent: Some(name.to_owned()),
            kind: Some(name.to_owned()),
        },
        proven: true,
        deed,
        area: Some(Area {
            left: 0.06,
            top,
            width: 0.88,
            height: 0.06,
        }),
        words: words.to_owned(),
        done: String::new(),
    };
    [
        act(1, "qa", Deed::Type, 0.502, "Type anya@harbor.example"),
        act(2, "design", Deed::Tap, 0.763, "Tap Use Face ID"),
    ]
}

pub(super) fn agents(cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let signs = std::iter::once(None).chain(AGENTS.map(Some));
    let signs = signs.map(|agent| {
        h_flex()
            .gap(space::S2)
            .type_meta()
            .text_color(muted)
            .child(sign_of(agent).mark(cursor::size::SIGN))
            .child(SharedString::from(agent.unwrap_or("The session's agent")))
    });
    h_flex()
        .flex_wrap()
        .gap(space::S6)
        .children(signs)
        .into_any_element()
}

pub(super) fn set_up(window: &mut Window, cx: &mut App) {
    let glass = Glass::best();
    let mut show = |title: &'static str, platform: &str, live: Live, cx: &mut App| {
        let screen = cx.new(|cx| Screen::new(title, platform, live, &glass, window, cx));
        screen.update(cx, |screen, cx| {
            screen.stand_at(0, title == NARROW, cx);
            screen.watch(true, window, cx);
        });
        (title, screen)
    };
    let mut screens = Vec::new();
    let mut feeds = Vec::new();
    if let Some(phone) = DemoPhone::default().live() {
        phone.hand().send(Act::Turn(Side::Right));
        screens.push(show("Turned", "ios", phone, cx));
    }
    for (title, platform, size, state) in samples() {
        let (live, feed) = Live::open("", source(platform), |_, _| Ok(()));
        if !matches!(state, State::Starting(_))
            && let Some(picture) = paper(size)
        {
            feed.show(picture);
        }
        feed.say(state);
        screens.push(show(title, platform, live, cx));
        feeds.push(feed);
    }
    let (agents, news) = channel(AGENTS.len());
    if let Some(phone) = DemoPhone::default().live() {
        let (title, screen) = show(CURSORS, "ios", phone, cx);
        screen.update(cx, |screen, cx| screen.hear_agents(CURSORS, news, cx));
        screens.push((title, screen));
        for act in at_work() {
            let _ = agents.send(News::Began(Arc::new(act)));
        }
    }
    cx.set_global(Samples {
        screens,
        _feeds: feeds,
        _agents: agents,
    });
}

pub(super) fn devices(cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let screens = cx.try_global::<Samples>().map(|samples| &samples.screens);
    let screens = screens.into_iter().flatten().map(|(title, screen)| {
        v_flex()
            .w(if *title == NARROW {
                (width::NOTE / 3.).px()
            } else {
                width::NOTE - space::S12
            })
            .h(size::PLAN)
            .gap(space::S2)
            .child(div().type_meta().text_color(muted).child(*title))
            .child(div().flex_1().min_h_0().child(screen.clone()))
    });
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .children(screens)
        .into_any_element()
}
