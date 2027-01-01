use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{Lack, ProjectId, time};
use ade_project::knowledge::{Places, servers_not_to_start};
use ade_services::ToolWeights;
use chrono::{DateTime, Utc};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Task};

use super::page::around;
use super::{Around, Connections};
use crate::cockpit::Cockpit;

#[derive(Clone, Debug)]
pub struct Weighed {
    pub at: DateTime<Utc>,
    pub told: Result<Arc<ToolWeights>, Lack>,
}

#[derive(Default)]
pub struct Weights {
    known: HashMap<ProjectId, Weighed>,
    weighing: Option<(ProjectId, Task<()>)>,
}

impl Weights {
    pub fn of(&self, project: ProjectId) -> Option<&Weighed> {
        self.known.get(&project)
    }

    pub fn is_weighing(&self, project: ProjectId) -> bool {
        let weighing = self.weighing.as_ref();
        weighing.is_some_and(|(known, _)| *known == project)
    }

    pub(super) fn pretend(&mut self, project: ProjectId, weighed: Weighed) {
        self.known.insert(project, weighed);
    }
}

impl Connections {
    pub fn weights(&self) -> &Weights {
        &self.weights
    }

    fn weigh(
        &mut self,
        project: ProjectId,
        around: Around,
        places: Places,
        cx: &mut Context<Self>,
    ) {
        let is_busy = self.weights.weighing.is_some();
        let Some(finds) = self.finds.clone().filter(|_| !is_busy) else {
            return;
        };
        let weighs = cx.background_spawn(async move {
            let not_to_start = servers_not_to_start(&places);
            let not_to_start = not_to_start.ok_or(Lack::NotAllowed(String::new()))?;
            let program = finds(&around).claude.ok_or(Lack::NoProgram)?;
            ToolWeights::of(&program, &around.root, &not_to_start).map(Arc::new)
        });
        let weighing = cx.spawn(async move |this, cx| {
            let told = weighs.await;
            let _ = this.update(cx, |this, cx| {
                let at = time::now();
                this.weights.known.insert(project, Weighed { at, told });
                this.weights.weighing = None;
                cx.notify();
            });
        });
        self.weights.weighing = Some((project, weighing));
        cx.notify();
    }
}

pub(crate) fn weigh_in(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    places: Places,
    cx: &mut App,
) {
    let known = cockpit.read(cx);
    let Some(root) = known.state().project(project).map(|it| it.root.clone()) else {
        return;
    };
    let around = around(known, root, cx);
    let connections = known.connections().clone();
    connections.update(cx, |connections, cx| {
        connections.weigh(project, around, places, cx);
    });
}
