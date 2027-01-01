mod agents;
mod bar;
mod board;
mod broke;
mod collide;
mod crowd;
mod forge;
mod git;
mod hears;
mod linked;
mod looks;
mod memory;
mod minute;
mod phones;
mod road;
mod rule;
mod services;
mod side_talk;
mod table;

use std::collections::VecDeque;
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, EventBus, GoBack, Played, Player, Returns, Scene, SessionId, Staged,
};
use ade_mcp::Toolbox;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Global, Task};
use tokio::sync::mpsc::unbounded_channel;

use crate::cockpit::{Cockpit, PanelTab};
use crate::demo;
use crate::glass::Screen;
use crate::panel::Panel;
use crate::quit;
use crate::shell::Shell;
use agents::{Agents, Errand};
use git::Made;

pub use memory::remembers;
pub use minute::begin;
pub use phones::{demo_toolbox, pass, scene_toolbox, toolbox_for};

pub struct Stage {
    cockpit: Entity<Cockpit>,
    panel: Entity<Panel>,
    agents: Agents,
    player: Player,
    returns: Returns,
    phone: Option<SessionId>,
    errands: Option<VecDeque<Errand>>,
    board: Option<board::OnTheBoard>,
    minute: Option<minute::Minute>,
    walk: road::Walk,
    playing: Option<Task<()>>,
    _heard: [Task<()>; 2],
}

struct OnStage(Entity<Stage>);

impl Global for OnStage {}

struct Cast {
    events: Vec<BusEvent>,
    turns: Vec<(SessionId, Duration)>,
    closed_at: Option<i64>,
    player: Player,
}

fn stand(
    cast: Cast,
    shell: &Entity<Shell>,
    toolbox: Toolbox,
    bus: &EventBus,
    cx: &mut App,
) -> Entity<Stage> {
    let Cast {
        events,
        turns,
        closed_at,
        player,
    } = cast;
    let (ear, prompts) = unbounded_channel();
    let view = shell.read(cx);
    let (cockpit, session) = (view.cockpit().clone(), view.session().clone());
    let panel = view.panel().clone();
    let agents = minute::sessions_in(&events);
    let lent = toolbox.clone();
    cx.on_app_quit(move |_| {
        phones::end();
        lent.close_all();
        async {}
    })
    .detach();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.was_closed_at(closed_at);
        cockpit.receive(events.into_iter().map(BusRecv::Event).collect(), cx);
        cockpit.stand_in(agents.iter().copied(), ear, cx);
        for agent in agents {
            show_git(cockpit, agent, cx);
        }
        cockpit.use_tools(toolbox.clone(), None, cx);
    });
    session.update(cx, |view, cx| {
        for (session, turn) in turns {
            view.clock_from(session, turn, cx);
        }
    });
    let replies = bus.subscribe();
    cx.new(|cx| Stage {
        cockpit,
        panel,
        agents: Agents::with(toolbox),
        player,
        returns: Returns::default(),
        phone: None,
        errands: phones::errands_of_the_film(),
        board: None,
        minute: None,
        walk: road::Walk::default(),
        playing: None,
        _heard: [hears::the_bus(replies, cx), hears::the_person(prompts, cx)],
    })
}

fn put(stage: Entity<Stage>, cx: &mut App) {
    cx.set_global(OnStage(stage));
}

pub fn set(scene: Scene, shell: &Entity<Shell>, toolbox: Toolbox, bus: &EventBus, cx: &mut App) {
    let Staged {
        events,
        shown,
        phone,
        turns,
        left_at,
        player,
        returns,
        task,
    } = scene.set();
    for device in phones::lent_in(scene) {
        if let Some(Err(error)) = phone.map(|phone| toolbox.hand_over(phone, device)) {
            tracing::warn!(%error, "the demo phone was not handed over");
        }
    }
    let table = table::Table::of(scene);
    let events = match &table {
        Some(table) => table.holds(events),
        None => events,
    };
    let events = crowd::with_more(events);
    let cast = Cast {
        events,
        turns,
        closed_at: left_at.map(|left| left.timestamp_millis()),
        player,
    };
    quit::plays_a_host(cx);
    let stage = stand(cast, shell, toolbox.clone(), bus, cx);
    let cockpit = shell.read(cx).cockpit().clone();
    let panel = shell.read(cx).panel().clone();
    let way = stage.read(cx).walk.way.clone();
    let walks = shown.filter(|_| scene == Scene::Road);
    if let Some(walks) = walks {
        stage.update(cx, |stage, cx| stage.walks(walks, cx));
    }
    cockpit.update(cx, |cockpit, cx| {
        if let Some(sent) = shown.filter(|_| scene.has_a_pr() && walks.is_none()) {
            show_what_was_sent(cockpit, sent, cx);
        }
        if scene.has_a_collision() {
            collide::set(cockpit, cx);
        }
        if let Some(shown) = shown.filter(|_| scene == Scene::Rule) {
            rule::offer(cockpit, shown, cx);
        }
        if let Some(shown) = shown {
            cockpit.stages_the_points(shown, &returns.points);
            let told = cockpit.state().timeline(shown);
            let edits = told.map(git::edits_of_each_request).unwrap_or_default();
            cockpit.stages_the_edits(edits);
            cockpit.open_session(shown, cx);
        }
        if let Some(phone) = phone {
            cockpit.watch_devices(phone, cx);
            cockpit.show_panel(PanelTab::Preview, cx);
        }
        if scene.has_a_team() {
            cockpit.show_panel(PanelTab::Team, cx);
        }
        if scene.has_a_pr() {
            forge::follow((scene, way), cockpit, cx);
        }
        if let Some(shown) = shown.filter(|_| scene == Scene::PrGreen) {
            forge::began_from_an_issue(shown, cockpit, cx);
        }
        if let Some(shown) = shown.filter(|_| scene.seeks_when_it_broke()) {
            broke::set(scene, shown, cockpit, cx);
        }
        if let Some(shown) = shown.filter(|_| scene == Scene::PrMerged) {
            cockpit.lags_behind((shown, forge::NUMBER));
        }
        if scene == Scene::Why {
            cockpit.tells_reasons_without_git();
            cockpit.show_panel(PanelTab::Changes, cx);
        }
    });
    if let Some((session, task)) = shown.zip(task) {
        cockpit.update(cx, |cockpit, cx| cockpit.stand_in_starts(session, cx));
        let chat = shell.read(cx).session().clone();
        chat.update(cx, |chat, cx| chat.queue_for(session, task, cx));
    }
    let of = cockpit
        .read(cx)
        .selected_project()
        .map(|project| project.id);
    if let Some(project) = of {
        services::set(project, &cockpit, &panel, cx);
    }
    if let Some(table) = table {
        table.comes_to(scene, shell, cx);
    }
    looks::set(scene, shown, &cockpit, cx);
    bar::set(shell, cx);
    let page = shell.read(cx).board().clone();
    let shown = shown.filter(|_| scene.has_a_board());
    let run = shown.and_then(|session| board::set(scene, session, &cockpit, page, &toolbox, cx));
    stage.update(cx, |stage, _| {
        stage.phone = phone;
        stage.board = run;
        stage.returns = returns;
    });
    put(stage, cx);
}

pub fn current(cx: &App) -> Option<Entity<Stage>> {
    cx.try_global::<OnStage>().map(|on| on.0.clone())
}

fn show_git(cockpit: &mut Cockpit, session: SessionId, cx: &mut Context<Cockpit>) {
    let Some(known) = cockpit.state().session(session).cloned() else {
        return;
    };
    let view = git::view_of(&known, cockpit.state().timeline(session));
    cockpit.show_git(known.project_root.clone(), view, cx);
}

fn show_clean_git(
    cockpit: &mut Cockpit,
    session: SessionId,
    made: Made,
    cx: &mut Context<Cockpit>,
) {
    if let Some(known) = cockpit.state().session(session).cloned() {
        let view = git::after_the_commit(&known, made);
        cockpit.show_git(known.project_root.clone(), view, cx);
    }
}

fn show_what_was_sent(cockpit: &mut Cockpit, session: SessionId, cx: &mut Context<Cockpit>) {
    let Some(known) = cockpit.state().session(session).cloned() else {
        return;
    };
    let mut view = git::view_of(&known, None);
    forge::sent(&mut view);
    cockpit.show_git(known.project_root.clone(), view, cx);
}

impl Stage {
    pub fn cue(&mut self, cx: &mut Context<Self>) -> bool {
        self.playing = None;
        self.play(cx)
    }

    pub fn cues_left(&self) -> usize {
        self.player.cues_left()
    }

    pub fn is_ready(&self, cx: &App) -> bool {
        self.board.as_ref().is_none_or(|board| board.is_ready(cx)) && self.has_its_phone(cx)
    }

    fn has_its_phone(&self, cx: &App) -> bool {
        self.phone.is_none_or(|phone| {
            let screens = self.panel.read(cx).screens(phone);
            screens.iter().any(|screen| {
                let screen = screen.read(cx);
                screen.is_filled() && screen.is_settled()
            })
        })
    }

    pub fn is_settled(&self, cx: &App) -> bool {
        self.board.as_ref().is_none_or(|board| board.is_settled(cx)) && self.phone_is_settled(cx)
    }

    fn phone_is_settled(&self, cx: &App) -> bool {
        self.phone.is_none_or(|phone| {
            let screens = self.panel.read(cx).screens(phone);
            let held = |screen: &Entity<Screen>| screen.read(cx).is_waited_for();
            let resting = phones::is_waited_for() || screens.iter().any(held);
            (self.agents.are_idle() || resting)
                && screens.iter().all(|screen| screen.read(cx).is_settled())
        })
    }

    fn play(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(played) = self.player.play() else {
            return false;
        };
        let Played {
            events,
            called,
            shows,
            tells,
            left_at,
        } = played;
        if let Some(left) = left_at {
            self.cockpit.update(cx, |cockpit, _| {
                cockpit.was_closed_at(Some(left.timestamp_millis()));
            });
        }
        self.tell(events, cx);
        if let Some(telling) = tells {
            demo::tells(telling, cx);
        }
        if let Some(place) = shows {
            self.shows(place, cx);
        }
        if let Some(phone) = self.phone {
            let errands: Vec<Errand> = match &mut self.errands {
                Some(errands) => errands.pop_front().into_iter().collect(),
                None => called.into_iter().map(Errand::from).collect(),
            };
            for errand in errands {
                self.agents.call(phone, errand);
            }
        }
        true
    }

    fn go_on(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if !self.player.leads(session) {
            return;
        }
        self.playing = Some(cx.spawn(async move |this, cx| {
            loop {
                let pause = this.update(cx, |stage, _| stage.player.pause());
                let Ok(Some(pause)) = pause else {
                    return;
                };
                rest(pause, cx).await;
                if this.update(cx, |stage, cx| stage.play(cx)).is_err() {
                    return;
                }
            }
        }));
    }

    fn goes_back(&mut self, wanted: &GoBack, cx: &mut Context<Self>) {
        let events = self.returns.plays(wanted);
        self.cockpit.update(cx, |cockpit, _| {
            cockpit.stages_the_points(wanted.session_id, &self.returns.points);
        });
        self.tell(events, cx);
    }

    fn tell(&self, events: Vec<BusEvent>, cx: &mut Context<Self>) {
        let (sessions, traces): (Vec<BusEvent>, Vec<BusEvent>) = events
            .into_iter()
            .partition(|event| matches!(event, BusEvent::Session(_)));
        let told = minute::sessions_in(&sessions).into_iter().chain(self.phone);
        let committed: Vec<(SessionId, Made)> = told
            .filter_map(|session| Some((session, self.made_by(session)?)))
            .collect();
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(traces.into_iter().map(BusRecv::Event).collect(), cx);
            for event in &sessions {
                if let BusEvent::Session(session) = event {
                    show_git(cockpit, session.id, cx);
                }
            }
            for (session, made) in committed {
                show_clean_git(cockpit, session, made, cx);
            }
            cockpit.receive(sessions.into_iter().map(BusRecv::Event).collect(), cx);
        });
    }
}

async fn rest(pause: Duration, cx: &mut gpui_kit::AsyncApp) {
    cx.background_executor().timer(pause).await;
}
