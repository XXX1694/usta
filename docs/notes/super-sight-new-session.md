## Changelog

- New session begins with the question "What should Claude do?": Enter starts with what you wrote, an empty field starts an empty session.

## Progress

- The task of a new session waits in its queue from the start (`Cockpit::say_first`) and goes when Claude Code is ready, after its own first questions. In a new worktree it travels with `SlotStart::task`.
- What was written in the form stays when the form is left, until a session began with it.
- The words of `new_session/` come from the catalogue.

## Design

- The New session dialog: the first row is the task, `folio::lines`, a field that grows to six lines over the usual line of a field, with "What should Claude do?" as its hint. It has the keyboard when the dialog opens, unless something has to be repaired first. Enter starts, ⇧Enter makes a new line. It is there for Claude only: Usta writes nothing into Codex or a shell.
