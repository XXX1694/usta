## Progress

- The five experiments of the harness are written down before they run: `crates/ade-bench/window.toml`, explained in `docs/HARNESS.md`. The trials `small`, `promises` and `compact` live in `crates/ade-bench/src/trials.rs` only, so nothing a person gets from Usta has changed.
- `ade-bench window` runs them in one go, `ade-bench verdict` answers accept, take back or not shown. A run counts once in `live-runs.log`, a session of four tasks four times. The window stops at the limit of runs, at 90 % of the plan, below 15 GiB on the disk, after five faults (a run that broke off comes again after a minute), on a file named `stop` and on Ctrl-C, and then ends the agents it started.
- `scripts/bench-rehearsal.sh` plays the window with a stand-in for the model.
- What an agent of the bench leaves in the temporary folder lies in the room of its run and goes with it, folders without permissions included. A night of hard tasks left several GiB behind before.
