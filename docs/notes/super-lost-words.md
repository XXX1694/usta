## Changelog

- An agent, a terminal or a check that sometimes opened and never said a word starts now.

## Progress

- 2026-12-25. **A child could die before it ran.** On macOS `fork` in a process with several threads kills the child when another thread wakes `libnotify` for the first time in that very moment ("os_once_t is corrupt", crashed on the child side of fork). Rust sees no error, so a terminal stood open and empty for ever. In a tiny program 563 of 1 000 children died so, and none when the library was awake before. `ready_to_fork` in `ade-core` wakes it; every start of a child that forks calls it.
