use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use ade_core::Lack;
use ade_services::{Docker, Lsof};
use ade_words as say;
use gpui_kit::{App, Context};

use super::Cockpit;
use crate::tokens::services::SHELL_IS_KNOWN_FOR;

pub type FindsDocker = Arc<dyn Fn() -> Option<Docker> + Send + Sync>;
pub type AsksDocker = Arc<dyn Fn() -> Result<Docker, Lack> + Send + Sync>;
pub type FindsLsof = Arc<dyn Fn() -> Option<Lsof> + Send + Sync>;

#[derive(Clone)]
struct Seen {
    at: Instant,
    from: (PathBuf, PathBuf),
    docker: Docker,
}

#[derive(Default)]
pub(super) struct Asking {
    finds: Option<FindsDocker>,
    lsof: Option<FindsLsof>,
    is_real: bool,
    seen: Arc<Mutex<Option<Seen>>>,
}

impl Asking {
    pub(super) fn may_be_asked(&self) -> bool {
        self.finds.is_some()
    }
}

impl Cockpit {
    pub(super) fn finds_docker(&self) -> FindsDocker {
        let finds = self.services.asking.finds.clone();
        finds.unwrap_or_else(|| Arc::new(|| None))
    }

    pub fn may_ask_docker(&mut self, cx: &mut Context<Self>) {
        self.services.asking.finds = Some(Arc::new(Docker::locate));
        self.services.asking.is_real = true;
        self.connections()
            .clone()
            .update(cx, |connections, _| connections.may_look_around());
        cx.notify();
    }

    pub fn use_docker(&mut self, finds: FindsDocker, cx: &mut Context<Self>) {
        self.services.asking.finds = Some(finds);
        self.services.asking.is_real = false;
        cx.notify();
    }

    pub fn use_lsof(&mut self, finds: FindsLsof) {
        self.services.asking.lsof = Some(finds);
    }

    pub(crate) fn finds_lsof(&self) -> FindsLsof {
        let finds = self.services.asking.lsof.clone();
        finds.unwrap_or_else(|| Arc::new(Lsof::locate))
    }

    fn where_it_acts(&self, cx: &App) -> Option<(PathBuf, PathBuf)> {
        let session = self.session_of_the_panel()?;
        let root = self.state.project_of(session)?.root.clone();
        let shell = PathBuf::from(self.terminals.read(cx).shell());
        Some((shell, root))
    }

    pub fn docker_for_an_act(&self, cx: &App) -> Option<AsksDocker> {
        let finds = self.services.asking.finds.clone()?;
        let around = self.where_it_acts(cx);
        let around = around.filter(|_| self.services.asking.is_real);
        let seen = Arc::clone(&self.services.asking.seen);
        let silent = say::services::your_shell_did_not_answer().to_owned();
        Some(Arc::new(move || {
            let docker = finds().ok_or(Lack::NoProgram)?;
            let Some(from) = around.clone() else {
                return Ok(docker);
            };
            let docker = docker
                .as_in_the_terminal(&from.0, &from.1)
                .map_err(|_| Lack::Said(silent.clone()))?;
            let known = Seen {
                at: Instant::now(),
                from,
                docker: docker.clone(),
            };
            *seen.lock().unwrap_or_else(PoisonError::into_inner) = Some(known);
            Ok(docker)
        }))
    }

    pub fn docker(&self, cx: &App) -> Option<FindsDocker> {
        let asks = self.docker_for_an_act(cx)?;
        let finds = self.services.asking.finds.clone()?;
        let around = self.where_it_acts(cx);
        let seen = Arc::clone(&self.services.asking.seen);
        Some(Arc::new(move || {
            let known = seen.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let known = known.filter(|known| {
                let is_fresh = known.at.elapsed() < SHELL_IS_KNOWN_FOR;
                is_fresh && Some(&known.from) == around.as_ref()
            });
            match known {
                Some(known) => Some(known.docker),
                None => asks().ok().or_else(|| finds()),
            }
        }))
    }
}
