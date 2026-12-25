## Progress

- The status line of Claude Code names the PR of the branch (`TaskSession::pr`), so its number is known without `gh`. A PR whose branch is another one is let go once it is read.
- `cockpit/forge.rs` tells the keeper where every session stands and hears `BusEvent::Forge`; whoever keeps the followers later (the host of agents) publishes the same event. Everything stands behind `closed::Part::Links`.
- `forge::PrLine::of` turns what is known into one line, one sign and at most one step, in both tongues; `Foot::with` puts it into the foot of Changes after everything that is still to do here.
- Signing in is the person's: `Errand::SignIn` runs `gh auth login` or `glab auth login` in sight and closes when `auth status` is good.

## Design

- **A PR in the foot of Changes**: a sign, the line, under it the reason when something is missing. Amber stands only at a failed check, a conflict and asked changes; the green tick only at "all checks passed" and "merged". Without a connection the last line stands grey with its time.
- While there are edits, commits to push or newer commits on the server, the PR is one quiet line above them.
