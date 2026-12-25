use std::thread;
use std::time::Duration;

use tokio::sync::oneshot;

use super::Worker;
use super::server::Server;
use crate::life::{Happened, Life};
use crate::pool::Key;

const MOST_QUEUED: usize = 64 * 1024 * 1024;
const SEEKS_AGAIN_AFTER: Duration = Duration::from_mins(1);

impl Worker {
    pub(super) fn seeks_again(&mut self, key: &Key) {
        let now = self.now();
        let server = self.servers.get_mut(key);
        let server = server.filter(|server| now >= server.sought_at + SEEKS_AGAIN_AFTER);
        if let Some(server) = server {
            server.sought_at = now;
            self.happens(key, Happened::SoughtAgain);
        }
    }

    pub(super) fn leaves(
        &mut self,
        is_left: impl Fn(&Key) -> bool,
        within: Duration,
        gives: oneshot::Sender<()>,
    ) {
        let left = self.servers.keys().filter(|key| is_left(key));
        let left: Vec<Key> = left.cloned().collect();
        let mut ending = Vec::new();
        for key in left {
            let server = self.servers.get_mut(&key);
            if let Some(process) = server.and_then(|server| server.process.take()) {
                ending.push(thread::spawn(move || process.ends_within(within)));
            }
            self.happens(&key, Happened::Unneeded);
            self.homes.retain(|_, home| *home != key);
            self.servers.remove(&key);
        }
        thread::spawn(move || {
            for ending in ending {
                ending.join().ok();
            }
            gives.send(()).ok();
        });
    }

    pub(super) fn looks_whether_it_answers(&mut self, key: &Key) {
        let now = self.now();
        let Some(server) = self.servers.get(key) else {
            return;
        };
        let is_silent = self.is_silent_at(server).is_some_and(|at| at <= now);
        let is_overfull = server
            .process
            .as_ref()
            .is_some_and(|process| process.client.queued() > MOST_QUEUED);
        if is_overfull || is_silent && server.keeper.life() == Life::Starting {
            tracing::warn!("a language server does not answer");
            self.happens(key, Happened::Fell);
            if let Some(server) = self.servers.get_mut(key) {
                server.forgets_the_process();
            }
            return;
        }
        if server.is_silent != is_silent {
            let before = server.standing();
            if let Some(server) = self.servers.get_mut(key) {
                server.is_silent = is_silent;
            }
            self.tells_how_it_stands(key, Some(&before));
        }
    }

    pub(super) fn is_silent_at(&self, server: &Server) -> Option<Duration> {
        let client = &server.process.as_ref()?.client;
        let since = client.keeps_waiting_since()?;
        Some(since.saturating_duration_since(self.began) + self.ways.patience)
    }
}
