## Changelog
- Let Claude fix the checks of a pull request: a failed check goes to Claude with its log, up to three times, and you see which try it is. It stops by itself at the same error twice or when nothing was committed, and waits while you work in the session or your plan rests.

- Usta asks before Claude runs what it has just downloaded, in every mode: `curl … | sh`, `bash <(curl …)`, `sh -c "$(curl …)"`, or a file saved and started by one command.

## Progress
- The host does it (`ade-host/src/queue/mends.rs`): it follows the PR with a keeper of its own, reads the logs of the failed checks, and types them through `Desk::delivers` with the key `repair:<PR>:<commit>`, so one commit is sent once, whatever happens in between. The rule is `ade_core::forge::Repair::next`, the memory `forge_watch` and `forge_repairs`.
- Only the names of the checks and their logs are sent. The title of the PR, comments, reviews and issues are neither read nor sent, a test holds both.
- `OwnWords::of_a_repair` is the fourth way Usta may begin a turn (`tests/all/ways.rs`).
- The window asks with `BusEvent::Mends` and hears `BusEvent::Mending`. Without a host the button is not there.
- Asked for again after it stopped by itself, it gets three new tries; a message that never arrived is looked for in the conversation before it is typed again. Once off, the host asks the server nothing more.
- A log the server does not give is asked for again after two minutes, or when its limit ends, and the line says that it is waited for.
- `AgentIs` names who holds the repair after the message: the agent left, reached its limit, waits in the chat. After a restart the host recalls from `queue_sends` when the last message was heard. Asked for again after "it committed nothing", the same commit gets one more message with a key of its own (`repair:<PR>:<commit>:2`).
- A PR a window follows (`BusEvent::Forge`) is let through by the host now: before it was refused and every news of it stood in the journal as an error.

- `guard/downloaded.rs` follows what came from the network through one command: a pipe, a substitution, a name, a file. `shell_steps::linked` tells what feeds a step and what stands inside it. The rows go both ways in `guarded/commands.tsv`.
- The log of a check goes without the mark of a stranger's text, so the night does not stop at every command (decision 28). The question says who else may write in a log.
- `gh run view --log`, `--log-failed`, `gh pr diff`, `gh release view` and the logs of jobs mark the session (`guard/foreign.rs`).

## Known issues
- An agent that mends is told that Usta brings the next log. If it fetches one itself with `gh run view --log`, the session gets the mark, and in the night its next command waits for the person.
- What an archive holds (`curl … | tar xz && ./install.sh`), and what a program downloads by itself, is not seen.
- While it is on, the window and the host each ask the server about the same PR.
- A commit the person pushes by hand does not pause it, a message does.
- While the last checks run and nobody works, the Mac may fall asleep: it goes on after waking.

## Design
- The question is the usual dialog and not the card inside the panel that Polina drew.
