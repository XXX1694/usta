#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../../ade-core/tests/shared/own_process.rs"]
mod own_process;
#[path = "../../../ade-core/tests/shared/script.rs"]
mod script;

mod actions;
mod after_the_merge;
mod checkpoint;
mod checkpoint_safe;
mod checks_that_stash;
mod commit_hooks;
mod commit_seen;
mod diff;
mod foreseen;
mod history;
mod history_edges;
mod history_lines;
mod history_names;
mod history_seen;
mod include;
mod include_again;
mod left_locks;
mod meanwhile;
mod merge_tries;
mod merged_like_git;
mod pool;
mod pool_holders;
mod pool_lifecycle;
mod pool_names;
mod pool_nothing_lost;
mod pool_only_here;
mod private_files;
mod pull;
mod refused_early;
mod rehouse;
mod remote;
mod restore;
mod revert;
mod revert_shelf;
mod revert_staged;
mod secrets_of;
mod snapshot;
mod support;
mod taken_back;
mod unfinished;
mod watch;
