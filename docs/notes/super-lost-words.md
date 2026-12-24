## Changelog

- An agent, a terminal or a check could fail to start. The reason is gone, and a program that ends before its first word is started once more by itself; if that fails too, Usta says that it did not start.

## Progress

- 2026-12-25. **A child could die before it ran.** On macOS `fork` in a process with several threads kills the child when another thread wakes `libnotify` for the first time in that very moment ("os_once_t is corrupt", crashed on the child side of fork). Rust sees no error; the terminal hears of the end, but Usta called it "stopped by something". Seen in tests, never reported by a person. In a tiny program 563 of 1 000 children died so, and none when the library was awake before. `ready_to_fork` in `ade-core` wakes it; every start of a child that forks calls it.
- 2026-12-25. **Started once more, not twice.** A program that a signal ended before a word on the screen and before its first hook never ran: Usta starts it again by itself, and says "did not start" with the signal when that happens twice. Only within 2 s of its start: a command that worked in silence and was killed later was meant to stop. Whoever spoke or was heard is never started again, and a push never at all.
