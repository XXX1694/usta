## Changelog

- Usta keeps a log in `~/Library/Logs/Usta`: what went wrong inside it, also a crash. Settings, Usta, Show log opens the folder. No messages, keys or folder names are in it.

## Progress

- 2026-12-25. **A journal in a file** (`ade_core::journal`). Until now everything went to stderr, which nobody sees when the app is opened from Applications. `usta.log` is at most 2 MB, four older ones stay beside it (`usta.1.log` … `usta.4.log`), 10 MB in all; files 600, folder 700. `--data <file>` writes to `logs/` beside that file, `--demo`, `--smoke`, `--gallery` and tests write nothing. Own crates from INFO on, others from WARN on. It lives in `ade-core`, because the host process will need the same one.
- 2026-12-25. Who logs never waits for the disk: a line goes into a queue of 4 096 and a thread writes it. What came too fast is counted, not waited for ("5904 lines before this one … are left out"); the same line again and again becomes one line with a number.
- 2026-12-25. The last line is written, whatever ends Usta: the panic hook waits for the queue and adds the thread, the place and the stack; SIGSEGV, SIGBUS, SIGILL, SIGABRT, SIGFPE and SIGTRAP wait up to 300 ms, write `Usta was ended by signal 11` and then have their usual effect, so macOS still makes its report. Three tests kill a process. SIGKILL cannot be heard: the log then ends without `Usta quits`.
- 2026-12-25. **What is cleaned, in one place** (`ade_core::veil`, moved there from `ade-ui/src/trouble/report.rs`): `scrubbed` for what is copied into a report, `noted` for a line of the journal, `panicked` for the words of a panic. The journal is stricter: only the first line of a value, no quoted text except a plain name, a path to its end also with spaces, no JSON body, no branch names, not the name of the account or of the Mac. `NAME=value` and `password: value` are hidden for both now, also when the value is short.
- 2026-12-25. A dev build has no symbols (`strip = "symbols"`), so its stack has only offsets. The line `from the start of the program: 0x…` stands in every stack; `atos -o Usta.app/Contents/MacOS/ade-ui -l 0x0 <offset>` reads it with the same build.
