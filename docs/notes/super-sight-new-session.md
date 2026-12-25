## Changelog

- New session begins with the question "What should Claude do?": Enter starts with what you wrote, an empty field starts an empty session.
- A new session is called by the first words of its task from the first second.
- When a worktree is set up first, the task waits until the setup is done.

## Progress

- The task of a new session waits in its queue from the start (`Cockpit::say_first`) and goes when Claude Code is ready, after its own first questions. In a new worktree it travels with `SlotStart::task`.
- With "Run the setup first" the task has its own reason to wait, `Wait::Setup`, until the Setup tab ends (`cockpit/slots/setting_up.rs`). A setup that failed is told once and the task goes.
- What was written in the form is wiped only when it went with a session that began: not with Codex or a shell, not when the worktree could not be made, not when the project left meanwhile. While a worktree is prepared the form cannot be changed, and it looks for the fault at the project it was started for.
- `TaskSession::waits_with(task)` names a session by its task and sets `titled_by_its_task`, so `nothing_was_said` still knows that nothing was said. The mark is not stored: after a restart it is found again from the queue (`cockpit/first_tasks.rs`), whichever comes back first.
- The words of `new_session/` come from the catalogue.

## Design

- The New session dialog: the first row is the task, `folio::lines`, a field that grows to six lines over the usual line of a field, with "What should Claude do?" as its hint. It has the keyboard when the dialog opens, unless something has to be repaired first. Enter starts, ⇧Enter makes a new line. It is there for Claude only: Usta writes nothing into Codex or a shell, and says below the agent that a written task is kept.
- The line of a field with the keyboard is `foreground` in every form (`folio`), not `ring`: turquoise is left to the one primary action.
- The answers of the New session dialog stand in its foot and never scroll away; the rows above them scroll when the window is too low.
- While a form waits for its own action, its rows rest at `share::RESTS` and take no pointer.
