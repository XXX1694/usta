## Progress

- 2026-12-25. **A shell of the window at the host (step 6 of N-01).** With `USTA_HOST=1` a session of the kind Shell and every extra terminal open at `usta-host`, which has to lie beside the program of Usta; agents still open in the window. Without it nothing changes.
- `Terminal` has a second way: `Terminal::far` draws and scrolls like an own one, what is typed goes out as `FarOrder`, and `FarEnd` takes in the snapshot and the bytes. It answers no question of the program, the host does.
- `ade_host::Link` is the window's side: one connection for all terminals. It starts the host if there is none, attaches again after a break and is shown everything anew, and says of a terminal whose host died that it ended. A host that cannot start is tried again after 0.1 to 5 s, the reason is in `Link::trouble()`; the window does not show it yet.
- Closing a tab or ending a session ends the program (`End`, SIGHUP, after 3 s SIGKILL). Quitting Usta leaves it running, and until step 8 no window finds it again: another reason why the door stays shut.
- What a program does not take (more than 1 MiB is waiting, or one paste is over 8 MiB) is not lost in silence: the window says "The program did not take what you typed".
- A tab that is closed ends its program also when the terminal was not open yet, and a tab that starts anew (Setup, Push) ends the one before. The host ends only a program it still remembers: the number of one that is long gone may belong to somebody else.
- If the connection breaks, what could not be sent is told back ("The program did not take what you typed"), a terminal that was asked for and an end that was asked for are said again to the next host. What was sent and not read by the host is lost in silence; on a socket of the same Mac this happens only when the host dies, and its programs with it.
- A new theme reaches the host (`FarOrder::Palette`), so a program that asks for the colours is told those of today.
