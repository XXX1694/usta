## Progress

- 2026-12-25. **The window says what changes in a session (for step 7 of N-01).** Nine places in the cockpit copied a whole `TaskSession`, changed a field and published the copy. They now go through `Cockpit::change(id, SessionChange)`, a small list of what a window may change: how it settled, a note, a trouble that is over, mode, effort, model, branch and diff, folder. Nothing looks different: the window still applies it at once and publishes the session.
- With a host the same change goes over the wire as `BusEvent::Change`, and the host applies it to its own copy. Two sides that write at the same moment then no longer undo each other's fields.
