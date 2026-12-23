# The proof of a task

When a task is over, Usta puts together what was asked, what changed and what shows that it works, from the events of the session and without a model (`Proof::hear`, `Proof::unproven`, `Proof::is_proven`). A person who reads "proven" stops looking. So a wrong yes is worse than a wrong no, but a proof that is never given is worth nothing either.

A change is proven when:

- **A check passed after it.** A check is a run of the project's tests, linter, type checker or build: either one Usta ran itself (`TracePayload::Gate`), or a command of the agent (`TracePayload::Command`). It has to have started after the last change was finished. An event has a beginning and an end.
- **The result is the check's own.** The exit code of a command line is not always the exit code of the check in it. When nobody can tell whether the check itself passed, it has not passed. When nobody can tell whether it failed, it has not failed.
- **The check really checked something.** A runner that only prints its version, its help or a list of tests has checked nothing.
- **Nothing changed since.** Files are also changed by commands, not only by the editing tools. A command that plainly only reads changes nothing; any other may have changed files.
- **No check is left failing.** A check that failed stays open until the same check passes, however many others pass meanwhile.
- **A screen was looked at.** When files of a screen changed, somebody has to have seen them right on a device after the last change (`check_passed`).

A command the person did not allow (its output is `Not allowed`) never ran: it neither failed nor changed anything. A task without changes needs no proof.
