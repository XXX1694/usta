## Progress

- 2026-12-25. **A door for parts that are not ready.** `closed::Part::{Code, Links, Host}` and `is_open()`. In a release `Code` and `Links` are shut, in debug builds and tests they are open; `Host` is shut everywhere and opens with `USTA_HOST=1`. Whoever makes something visible for such a part names it in `Part::behind`: its actions (`"usta::OpenCode"`) disappear from the palette, the menu bar and the keys by themselves, its element ids (`marks`) are looked for by the test. What it draws itself asks `is_open()`.
- The test `closed.rs` opens the window as a release does (`as_in_a_release`) and walks past Home with the sidebar, a session, Settings and the palette. Opening a part for people is one line in `is_open`.
