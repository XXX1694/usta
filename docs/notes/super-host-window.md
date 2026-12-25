## Progress

- 2026-12-25. **A shell of the window at the host (step 6 of N-01).** With `USTA_HOST=1` a session of the kind Shell and every extra terminal open at `usta-host`, which has to lie beside the program of Usta; agents still open in the window. Without it nothing changes.
- `Terminal` has a second way: `Terminal::far` draws and scrolls like an own one, what is typed goes out as `FarOrder`, and `FarEnd` takes in the snapshot and the bytes. It answers no question of the program, the host does.
- `ade_host::Link` is the window's side: one connection for all terminals. It starts the host if there is none, attaches again after a break and is shown everything anew, and says of a terminal whose host died that it ended. A host that cannot start is tried again after 0.1 to 5 s, the reason is in `Link::trouble()`; the window does not show it yet.
- Closing a tab or ending a session ends the program (`End`, SIGHUP, after 3 s SIGKILL). Quitting Usta leaves it running, and until step 8 no window finds it again: another reason why the door stays shut.
- What a program does not take (more than 1 MiB is waiting, or one paste is over 8 MiB) is not lost in silence: the window says "The program did not take what you typed".
