## Progress

- 2026-12-25. A new crate, `ade-lsp`: a client for language servers with no crate of the protocol behind it. `wire` reads messages and passes over what a shell prints before them, `client` numbers questions, takes back those nobody waits for and always answers the server, `life` is a pure automaton (three falls in five minutes and it lies, ten minutes without a question and it rests), `book` sends only what changed, `place` turns UTF-16 into bytes, `pool::Servers` is one thread that owns every server: one for a root and a language, at most six, three of them of Rust.
- `Servers` never blocks: every question is a future, and dropping it cancels the question on the server.
- A server runs through the login shell (`Program::as_in_the_terminal`), so it finds the same programs as a terminal. It leads a group of its own, and the whole group ends with it.
- Tests speak with a pretended server, `tests/all/pretend.rs`: the test binary runs itself. No live server was started.
