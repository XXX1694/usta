use ade_core::{AgentKind, ProjectId, TaskSession};
use ade_services::Standing;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity};

use super::ground::OWN_SERVER;
use super::{Checked, Connections};
use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::ids;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    Connected(usize),
    NeedsSignIn(usize),
}

impl Stands {
    fn of(checked: &Checked) -> Option<Self> {
        let servers = checked.servers.as_ref().ok()?;
        let own = |name: &str| name == OWN_SERVER;
        let theirs = servers.servers.iter().filter(|server| !own(&server.name));
        let many = |standing| theirs.clone().filter(|it| it.standing == standing).count();
        match (many(Standing::NeedsSignIn), theirs.clone().count()) {
            (_, 0) => None,
            (0, _) => Some(Stands::Connected(many(Standing::Connected))),
            (waiting, _) => Some(Stands::NeedsSignIn(waiting)),
        }
    }

    fn said(self) -> String {
        match self {
            Stands::Connected(many) => say::connections::so_many_connected(many),
            Stands::NeedsSignIn(many) => say::connections::so_many_need_a_sign_in(many),
        }
    }
}

fn stands(connections: &Connections, project: ProjectId) -> Option<Stands> {
    Stands::of(connections.checked(project)?)
}

pub(crate) fn sign(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    is_tight: bool,
    cx: &App,
) -> Option<Button> {
    if !Part::Links.is_open() || session.agent != AgentKind::Claude {
        return None;
    }
    let project = session.project_id?;
    let stands = stands(cockpit.read(cx).connections().read(cx), project)?;
    let said = stands.said();
    let ink = match stands {
        Stands::Connected(_) => cx.theme().muted_foreground,
        Stands::NeedsSignIn(_) => cx.theme().foreground,
    };
    let target = cockpit.clone();
    let button = Button::new(ids::SESSION_MCP)
        .ghost()
        .text_color(ink)
        .accessibility_label(said.clone())
        .tooltip(say::connections::open_the_connections())
        .on_click(move |_, _, cx| {
            target.update(cx, |cockpit, cx| cockpit.show_connections_of(project, cx));
        });
    Some(match is_tight {
        true => button.icon(IconName::Plug),
        false => button.label(said),
    })
}
