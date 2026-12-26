use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use ade_files::RootWatch;
use serde_json::{Value, json};

use super::{Job, Worker};
use crate::pool::Key;
use crate::uri;

const NEW_FOR: Duration = Duration::from_secs(10);
const CREATED: u8 = 1;
const CHANGED: u8 = 2;
const DELETED: u8 = 3;

fn happened_to(path: &Path) -> &'static [u8] {
    let Ok(known) = fs::metadata(path) else {
        return &[DELETED];
    };
    let age = known.created().ok().and_then(|at| at.elapsed().ok());
    match age.is_some_and(|age| age > NEW_FOR) {
        true => &[CHANGED],
        false => &[CREATED, CHANGED],
    }
}

pub(super) fn watches(key: &Key, jobs: Sender<Job>) -> Option<RootWatch> {
    let tongue = key.tongue;
    let is_wanted = move |path: &Path| tongue.is_made_of(path);
    let watch = RootWatch::begin(&key.root, is_wanted, move |paths| {
        jobs.send(Job::ChangedOnTheDisk(paths)).ok();
    });
    watch
        .inspect_err(|error| tracing::warn!(%error, "a language server does not hear of the disk"))
        .ok()
}

impl Worker {
    pub(super) fn changed_on_the_disk(&mut self, paths: &[PathBuf]) {
        let mut stirred = Vec::new();
        for (key, server) in &self.servers {
            let inside = paths.iter().filter(|path| path.starts_with(&key.root));
            let changes = inside.flat_map(|path| {
                let uri = uri::of(path);
                let kinds = happened_to(path).iter();
                kinds.map(move |kind| json!({ "uri": uri, "type": kind }))
            });
            let changes: Vec<Value> = changes.collect();
            if !changes.is_empty() {
                let told = json!({ "changes": changes });
                server.tell("workspace/didChangeWatchedFiles", Some(&told));
                stirred.push(key.clone());
            }
        }
        for key in stirred {
            self.looks_again(&key);
            if self.is_in_hands(&key.root) {
                self.owes_a_check(&key);
            }
        }
    }
}
