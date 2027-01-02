use std::path::PathBuf;

use ade_core::{Lack, ProjectId};
use ade_services::Known;
use ade_words as say;
use chrono::Local;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, Stateful, Window, div};

use super::card::cards;
use super::card_view::{card, ink};
use super::connect::{connect, sign_in, sign_in_to};
use super::counting::counting;
use super::row::{Told, Way, of_a_known, of_a_tool};
use super::{Around, Checked, Connections, Tool};
use crate::choice::{Hang, Options, choice};
use crate::closed::Part;
use crate::cockpit::{Cockpit, PanelTab};
use crate::fault::Mend;
use crate::ids;
use crate::page;
use crate::projects;
use crate::settings::line::Line;
use crate::tip;
use crate::tokens::{Type, press, size, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const MOST_WARNINGS: usize = 3;

fn project_now(cockpit: &Cockpit, connections: &Connections) -> Option<ProjectId> {
    let is_there = |id: &ProjectId| cockpit.state().project(*id).is_some();
    let chosen = connections.chosen().filter(is_there);
    let opened = || cockpit.selected_project().map(|project| project.id);
    let first = || cockpit.state().projects().first().map(|project| project.id);
    chosen.or_else(opened).or_else(first)
}

pub(super) fn around(cockpit: &Cockpit, root: PathBuf, cx: &App) -> Around {
    let terminals = cockpit.terminals().read(cx);
    Around {
        claude: terminals.claude_program().to_owned(),
        shell: terminals.shell().into(),
        root,
    }
}

fn look_at_the_tools(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let known = cockpit.read(cx);
    let connections = known.connections().clone();
    let project = project_now(known, connections.read(cx));
    let project = project.and_then(|project| known.state().project(project));
    let root = project.map(|project| project.root.clone());
    let Some(root) = root.or_else(std::env::home_dir) else {
        return;
    };
    let around = around(known, root, cx);
    connections.update(cx, |connections, cx| connections.looks(around, cx));
}

pub(crate) fn check_in(cockpit: &Entity<Cockpit>, project: ProjectId, cx: &mut App) {
    let known = cockpit.read(cx);
    let Some(root) = known.state().project(project).map(|it| it.root.clone()) else {
        return;
    };
    let person = known.person_in(&root);
    let around = around(known, root, cx);
    let connections = known.connections().clone();
    connections.update(cx, |connections, cx| {
        connections.check_as(project, around, Some(person), cx);
    });
}

pub(super) fn check_now(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let known = cockpit.read(cx);
    if let Some(project) = project_now(known, known.connections().read(cx)) {
        check_in(cockpit, project, cx);
    }
}

pub(super) fn takes(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    way: &Way,
    window: &mut Window,
    cx: &mut App,
) {
    match (way, project) {
        (Way::HowToInstall(address), _) => cx.open_url(address),
        (Way::SignInTo(tool), _) => sign_in_to(cockpit, *tool, window, cx),
        (Way::Look, _) => look_at_the_tools(cockpit, cx),
        (Way::Run(errand), _) => Mend::Run(errand.clone()).run(cockpit, window, cx),
        (Way::CheckAgain, _) => check_now(cockpit, cx),
        (Way::Connect(known), Some(project)) => connect(cockpit, project, *known, window, cx),
        (Way::SignIn(name), Some(project)) => sign_in(cockpit, project, name, window, cx),
        (Way::OpenTerminal, Some(project)) => cockpit.update(cx, |cockpit, cx| {
            let sessions = cockpit.state().sessions().iter();
            let mut ours = sessions.filter(|session| session.project_id == Some(project));
            match ours.next().map(|session| session.id) {
                Some(session) => {
                    cockpit.open_session(session, cx);
                    cockpit.show_panel(PanelTab::Terminal, cx);
                }
                None => cockpit.open_project(project, cx),
            }
        }),
        (Way::Connect(_) | Way::SignIn(_) | Way::OpenTerminal, None) => {}
    }
}

fn tipped(row: Stateful<Div>, told: impl Into<SharedString>) -> Stateful<Div> {
    let told = told.into();
    row.tooltip(move |window, cx| tip::words(told.clone()).build(window, cx))
}

fn not_understood(line: &str, is_first: bool, cx: &App) -> Stateful<Div> {
    let named = is_first.then(|| page::hint(say::connections::unknown_state(), cx));
    let said = SharedString::from(line.to_owned());
    let words = v_flex()
        .min_w_0()
        .children(named)
        .child(div().min_w_0().child(said));
    let strange = page::entry(ids::connection(line))
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(words);
    tipped(strange, say::connections::unknown_state())
}

fn row(
    id: impl Into<SharedString>,
    told: Told,
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    is_unchecked: bool,
    cx: &App,
) -> Stateful<Div> {
    let id = id.into();
    let quiet = cx.theme().muted_foreground;
    let Told {
        name,
        aside,
        unseen,
        state,
        tone,
        way,
        detail,
    } = told;
    let spoken: Vec<&str> = [Some(name.as_str()), aside.as_deref(), unseen, state]
        .into_iter()
        .flatten()
        .collect();
    let spoken = SharedString::from(spoken.join(", "));
    let cockpit = cockpit.clone();
    let is_said_in_the_head = is_unchecked || matches!(way, Some(Way::Connect(_)));
    let unseen = unseen.filter(|_| !is_said_in_the_head);
    let unseen = unseen.map(|unseen| {
        div()
            .flex_none()
            .type_body()
            .text_color(quiet)
            .child(unseen)
    });
    let button = way.map(|way| {
        Button::new(ids::connection_way(&id))
            .label(way.label())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, window, cx| takes(&cockpit, project, &way, window, cx))
    });
    let aside = aside.map(|aside| {
        div()
            .id(ids::connection_aside(&id))
            .min_w_0()
            .truncate()
            .type_body()
            .text_color(ink(tone, cx))
            .child(SharedString::from(aside))
            .when_some(detail, tipped)
    });
    page::entry(ids::connection(&id))
        .py(space::S2)
        .min_h(size::ROW_TWO)
        .gap(space::S3)
        .aria_label(spoken)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .child(SharedString::from(name)),
        )
        .children(aside)
        .children(state.map(|state| div().flex_none().type_body().text_color(quiet).child(state)))
        .children(unseen)
        .children(button)
}

fn when(name: &str, checked: Option<&Checked>) -> String {
    match checked {
        Some(checked) => {
            let clock = checked.at.with_timezone(&Local).format("%H:%M");
            say::connections::checked_in(name, clock)
        }
        None => say::connections::not_checked_yet_in(name),
    }
}

fn trouble(checked: Option<&Checked>) -> Option<&'static str> {
    let lack = checked?.servers.as_ref().err()?;
    Some(match lack {
        Lack::NoProgram => say::connections::claude_is_not_here(),
        Lack::TimedOut => say::connections::took_too_long(),
        _ => say::connections::servers_could_not_be_listed(),
    })
}

fn head(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    connections: &Connections,
    cx: &App,
) -> Line {
    let quiet = cx.theme().muted_foreground;
    let known = cockpit.read(cx);
    let checked = project.and_then(|project| connections.checked(project));
    let name = |id: ProjectId| {
        let project = known.state().project(id);
        project
            .map(|project| project.name.clone())
            .unwrap_or_default()
    };
    let titled = match project {
        None => say::connections::no_projects_yet().to_owned(),
        Some(project) => when(&name(project), checked),
    };
    let title = match project {
        None => div()
            .type_body()
            .text_color(quiet)
            .child(SharedString::from(titled.clone()))
            .into_any_element(),
        Some(project) => {
            let all: Vec<ProjectId> = known.state().projects().iter().map(|it| it.id).collect();
            let options = Options::named(project, &all, name);
            let options = options.shown_as(titled.clone());
            let target = known.connections().clone();
            choice(
                ids::CONNECTIONS_PROJECT,
                Hang::Start,
                options,
                move |project, cx| {
                    target.update(cx, |connections, cx| connections.choose(project, cx));
                },
                cx,
            )
            .into_any_element()
        }
    };
    let is_checking = project.is_some_and(|project| connections.is_checking(project));
    let below = match is_checking {
        true => say::connections::checking(),
        false => trouble(checked).unwrap_or(say::connections::starts_the_servers()),
    };
    let target = cockpit.clone();
    let checks = match checked {
        Some(_) => say::connections::check_again(),
        None => say::connections::check(),
    };
    let check = Button::new(ids::CONNECTIONS_CHECK)
        .label(checks)
        .offered(cx.theme().foreground, cx)
        .idle(cx, is_checking)
        .on_click(move |_, _, cx| check_now(&target, cx));
    let (acts, act) = match project {
        Some(_) => (checks, check),
        None => (say::new_session::add_project(), projects::adds(cockpit, cx)),
    };
    let below = project.map(|_| below);
    let written = [Some(titled.as_str()), below, Some(acts)];
    let written = written.into_iter().flatten().collect::<Vec<_>>();
    let drawn = page::entry(ids::CONNECTIONS_HEAD)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .items_start()
                .child(title)
                .children(below.map(|below| page::hint(below, cx))),
        )
        .child(h_flex().flex_none().child(act));
    Line::told(written.join("\n"), drawn)
}

pub(crate) fn connections(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Vec<Line>> {
    if !Part::Links.is_open() {
        return None;
    }
    let known = cockpit.read(cx);
    let connections = known.connections().read(cx);
    let project = project_now(known, connections);
    let checked = project.and_then(|project| connections.checked(project));
    let is_unchecked = project.is_some() && checked.is_none();
    let row = |id: String, told: Told| {
        let way = told.way.as_ref().map(Way::label);
        let written = [
            Some(told.name.as_str()),
            told.aside.as_deref(),
            told.unseen.filter(|_| !is_unchecked),
            told.state,
            told.detail.as_deref(),
            way,
            Some(say::connections::connections()),
        ];
        let said = written.into_iter().flatten().collect::<Vec<_>>().join("\n");
        Line::told(said, row(id, told, cockpit, project, is_unchecked, cx))
    };
    let head = head(cockpit, project, connections, cx);
    let mut rows = vec![head];
    for tool in Tool::ALL {
        let way_in = tool.kind().and_then(|kind| known.way_in_to_a(kind));
        let told = of_a_tool(tool, connections, way_in);
        rows.push(row(tool.name().to_owned(), told));
    }
    let servers = checked.and_then(|checked| checked.servers.as_ref().ok());
    let mut after_the_cards = Vec::new();
    if let Some(chosen) = project {
        let weighed = connections.weights().of(chosen);
        for told in cards(checked, weighed) {
            let is_open = connections.is_unfolded(chosen, &told.key);
            let way = told.way.as_ref().map(Way::label).unwrap_or_default();
            let all = say::connections::connections();
            let said = format!("{}\n{way}\n{all}", told.spoken());
            rows.push(Line::told(said, card(&told, is_open, cockpit, project, cx)));
        }
        after_the_cards.extend(counting(cockpit, chosen, connections, cx));
    }
    for known in Known::ALL {
        if servers.is_some_and(|servers| servers.of_the(known).is_some()) {
            continue;
        }
        let told = of_a_known(known, project, connections);
        after_the_cards.push(row(known.name().to_owned(), told));
    }
    if let Some(servers) = servers {
        for (at, line) in servers.unknown.iter().enumerate() {
            let strange = not_understood(line, at == 0, cx);
            after_the_cards.push(Line::told(line.clone(), strange));
        }
        if !servers.warnings.is_empty() {
            let shown = servers.warnings.iter().take(MOST_WARNINGS);
            let shown = shown.cloned().collect::<Vec<_>>().join("\n");
            let warns = page::quiet_row(
                ids::CONNECTIONS_WARNINGS,
                say::connections::claude_warns(),
                cx,
            );
            let said = format!("{}\n{shown}", say::connections::claude_warns());
            after_the_cards.push(Line::told(said, tipped(warns, shown)));
        }
    }
    let ends_the_cards = project.is_some();
    let mut after_the_cards = after_the_cards.into_iter();
    let first = after_the_cards.next().map(|line| match ends_the_cards {
        true => line.under_a_rule(cx),
        false => line,
    });
    rows.extend(first);
    rows.extend(after_the_cards);
    Some(rows)
}
